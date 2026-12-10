# Epic 82 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et la préparation suit la proposition de la conception en attendant.

## Choix

- **C-82-0-1** (kickoff, 2026-12-05) — Le geste « attributs de ligne » (82-2) **appelle** la fonction de décision
  des gels de l'Epic 88 (`freezes::edit_permission`, gestes `VatAttributes` et `OtherAttributes`, 88-2 AC-5) au lieu
  de réécrire un contrôle des verrous de période et des exercices clos. Motif : l'Epic 88 a déjà écrit cette fonction
  pour ce geste et ne l'écrit pas lui-même (« pour qu'il n'existe pas deux fois ») ; une seconde table des gels
  serait ce que 88-2 supprime. Conséquence : le développement de 82-2 attend que l'Epic 88 soit dans `main` ou
  fusionné dans `epic/82-saisie-recodage`. Alternative écartée : contrôler en 82-2 le seul verrou de période et
  l'exercice clos (lettre de la conception, 2.2), puis rebrancher à la fusion de 88 — deux tables le temps d'un epic,
  et un rebranchement qui changerait le comportement d'un geste publié. Réversible avant le développement.
- **C-82-0-2** (kickoff, 2026-12-05) — Plafond de la story de solde fixé à **3 issues** (epic sans migration, plus
  petit que l'Epic 81, plafond 4 ; même plafond que l'Epic 88). Réversible au kickoff suivant.
- **C-82-0-3** (kickoff, 2026-12-05) — La branche de l'epic part de `epic/tva-1-codes` (Epic 81 non terminé) et s'y
  empile : les fiches se valident contre le modèle de l'Epic 81 tel qu'il est sur sa branche et dans ses fiches
  ouvertes, et chaque fiche nomme les stories de l'Epic 81 dont elle dépend ; l'étape 0 du développement relit ces
  dépendances au code. Alternative : attendre la fin de l'Epic 81 pour écrire les fiches ; écartée (consigne de
  préparation).

- **C-82-0-4** (orchestrateur, validation P2 de 82-2) — 82-2 découpée en 82-2a (serveur) et 82-2b (écran) ; tranche
  Q-82-2-5. La demande que 81-4b livre elle-même la fonction de contrôle de TVA reste une question pour l'Epic 81
  (Q-82-2-6). Réversible avant le développement.
- **C-82-0-5** (orchestrateur, tranche Q-82-5-22 et Q-82-1a-2) — Le compte de TVA où l'on pose une ligne de TVA se
  choisit par **une seule** fonction partagée par 82-1a et 82-5a (`compte_tva_designe`, `CompteTvaDesigne`) : le compte
  désigné dans les réglages de facturation, contrôlé par son rôle ; les réglages se lisent par une seule lecture sans
  création ni verrou (`find_by_company`, C-82-1a-11, C-82-5-25). Écrites par la première des deux stories qui arrive.
  Alternative écartée : le compte de TVA par rôle singleton (deux règles pour un même choix).
- **C-82-0-6** (orchestrateur) — Les signaux de découpage par recyclage levés sur des fiches d'écran à deux modules
  (82-1b P2, 82-5b P4, 82-2b P3 à P6) et sur 82-1a (P4, P5) sont déclarés et **non suivis** : défauts de rédaction
  distincts d'une passe à l'autre, sévérité en baisse, aucune dispersion de modules (amendement D5 de la règle de
  splitting). Chaque fiche l'écrit à son Change Log.
- **C-82-0-7** (orchestrateur) — 82-4 réemploie la mécanique de 82-3b (projection, aperçu, boucle de lot,
  `FailedRecoding`, bornes) et l'écran de 82-3c (onglet de la même page), plutôt que de créer une seconde famille de
  routes et un second écran (DRY).
- **C-82-0-8** (orchestrateur) — Aucune fusion dans la branche de l'epic ne laisse une garde rouge : une story qui
  ajoute des codes `VAT_*` au tableau de la § 10 de `docs/api-external.md` les classe elle-même dans la garde de 81-5a
  (`AUTRES_CODES_VAT`), même si c'est une story serveur (82-3b : C-82-3b-19 ; 82-4a : C-82-4a-14).
- **C-82-0-9** (orchestrateur, fusion de `epic/tva-8-gels`, `61fce3404`) — Ordre des refus du `PUT` d'une écriture
  (`journal_entries::update_in_tx`) : contrôles de TVA de l'Epic 81, puis un appel unique à `refuse_frozen` (gel
  complet, verrou de période, gel des montants). Les deux ordres déclarés tiennent (TVA avant le verrou ; gel complet
  avant le verrou) ; la seule relation neuve est qu'un refus `VAT_*` (400) précède `ACCOUNT_FROZEN` (409). Alternative
  écartée : insérer la TVA entre le gel complet et le verrou, ce qui coupait `refuse_frozen` en deux. Réversible
  (ordre de deux blocs) ; à relire à la revue du code d'intégration. Le no-op garde la classification de l'Epic 88,
  complétée de la comparaison des colonnes de TVA : un code TVA est un attribut (permis sous gel des montants).
- **C-82-0-10** (orchestrateur, même fusion) — Le squash du schéma de test garde la forme minimale de l'Epic 81
  (C-1a-rp1-1), les deux colonnes de gel ajoutées après `default_vat_code_id` ; contrôlé par une régénération sur le
  serveur de test (seule différence normalisée : deux lignes propres au client). Gates de la fusion : nextest
  7785/7785 (20 ignorés), Vitest 7235, check, lint, build verts (`9907a58d8`).
- **C-82-0-11** (orchestrateur, développement) — Les stories serveur qui ajoutent des codes `VAT_*` au § 10 de
  `docs/api-external.md` (82-1a, 82-5a, 82-3b, 82-4a) se développent **sans attendre** la garde `AUTRES_CODES_VAT` de
  81-5a, absente de la branche : leurs codes sont relevés au Dev Agent Record et **classés par la fusion de 81-5a**
  dans la branche de l'epic, qui doit laisser la garde verte (C-82-0-8 tenu au moment où la garde existe). Écarte
  l'attente prescrite par la fiche 82-3b (« on attend ») : sans garde, aucune fusion ne la fait rougir. Réversible.
  *(Annoté le 2026-12-05 : la coordination maintient l'attente de la fiche pour 82-3b et ce qui en dépend (82-4a) ;
  le choix ne vaut donc que pour 82-1a et 82-5a, déjà développées.)*
- **C-82-0-12** (orchestrateur, fusion de 82-2a, `24b61c6ce`) — `vat_lines::role_et_type` existait deux fois
  (82-1a, revue P1 : `pub` ; 82-2a : `pub(crate)`, identique) : la version publique est gardée, sa doc nomme les
  trois appelants ; `controler_lignes` garde la forme de 82-2a (mince appelant de `controler_tva_in_tx`), avec la
  juridiction de 81-1c. Registres recomptés : inventaire 180, tracées 171, registre élargi 184, `sans_ecriture`
  147, `routes/journal_entries.rs` 11 / 12 ; `securite.tex` « 171 des 180 », « 171 + 4 + 5 = 180 ».
- **C-82-0-13** (orchestrateur) — Mémoire de la station critique (2026-12-05) : un seul travail lourd à la fois pour
  tout l'epic, par le verrou `.lourd.lock` que prennent les scripts de gate (hors dépôt).
- **C-82-0-14** (orchestrateur, 2026-12-06) — La vérification du frontend et de l'E2E de 82-3a, après une remédiation
  P2 dont seul le chemin serveur avait été rejoué, est reportée au gate d'intégration qui suit la reprise de 81-5a
  (Vitest, check, build, E2E `account-vat-defaults.spec.ts` et `accounts.spec.ts`), pour ne pas doubler les runs
  lourds pendant que l'Epic 81 tient la station pour ses gates de fin d'epic. Si ce gate rougit sur 82-3a, la
  correction se fait dans l'epic avec une passe ciblée.
- **C-82-0-15** (orchestrateur, 2026-12-07) — Un commit de remédiation qui ne touche, dans `crates/kesh-db/`, que des
  tests et des commentaires (82-3b, `fbe40ced4`) se contente d'une nextest ciblée des binaires touchés ; la nextest
  complète du dernier commit de code fait foi, et le gate d'intégration de l'epic la rejoue. Les stories d'écran sans
  Rust (82-1b, 82-2b) jouent leur E2E par l'orchestrateur quand une cible cargo se libère (deux cibles de story au
  plus sur la station).
- **C-82-0-16** (orchestrateur, 2026-12-07, `12466b3b1`) — Les remèdes `vat-recoding-remedy-fiscal-year-closed` et
  `-later-fiscal-year-closed` de 82-3c, dont la story n'avait pas rejoué les gardes Rust des catalogues (disque),
  prescrivaient une réouverture sans borne ni ordre ; la nextest d'intégration (`kesh-i18n`, `loader::tests`) l'a
  relevé, et la correction a été faite dans l'epic, sur le modèle des remèdes existants (quatre locales, replis,
  tests). Passe ciblée : le gate d'intégration final (gardes vertes). Leçon : une story qui ne compile pas Rust joue
  quand même `cargo nextest run -p kesh-i18n` et `--test textes_coherents` (sans base, sans verrou) dès qu'elle
  touche un catalogue — appliqué à 82-6 et 82-4b.
- **C-82-0-17** (agent d'intégration, fusion de `main` v0.25.0, `7c439d020`) — La migration de la 81-1c,
  `20261205000001_vat_jurisdiction`, portait la **même version** que `20261205000001_payment_batch_pain001_download`,
  publiée par la 89-1 en v0.25.0 : sqlx indexe `_sqlx_migrations` par version, et une base 0.25.0 aurait refusé de
  démarrer (`VersionMismatch`, checksum différent pour une version déjà appliquée). Option retenue : renuméroter la
  migration **jamais publiée**, en `20261205000002_vat_jurisdiction` (contenu inchangé, hors la version de la ligne
  `DELETE FROM _sqlx_migrations` de son commentaire de retour) ; `migrations.sha384`, `backup.rs` (absences admises),
  l'audit des migrations, le squash, les commentaires de tests suivent. Alternative écartée : toucher la migration
  publiée (P8). Conséquence : les bases de dev qui portent l'ancienne version doivent être recréées, et la branche
  `epic/tva-1-codes` porte encore l'ancien nom (même renumérotation à faire à sa propre reprise de `main`).
  Réversible tant que l'Epic 81 n'est pas publié.
- **C-82-0-18** (agent d'intégration, même fusion) — Page des articles : la tva1-2b (#395) gardait le taux d'un
  article hors de la liste par défaut, marqué « (hors vigueur) », et refusait l'enregistrement ; la 89-7 (#1854, P1,
  publiée) vide le champ, affiche un avis et marque la ligne « Taux désactivé ». Les deux refusent d'enregistrer sans
  un taux de la liste et ne remplacent jamais le taux en silence : la présentation de la 89-7 est retenue (publiée,
  documentée, couverte par ses tests et son E2E), la liste par défaut (taux actifs non échus) et la création
  provisoire de la tva1-2b sont gardées ; l'option « (hors vigueur) », son refus et leurs deux clés sont retirés.
  Question ouverte : Q-82-0-4. Réversible.
- **C-82-0-19** (agent d'intégration, même fusion) — Écran des taux : le cache des taux est vidé à chaque `load()`
  (89-7, #1933) **et** à la fin de chaque tentative de mutation (tva1-2b, AC-1 — seul chemin qui couvre une
  création refusée, sans relecture de la liste) ; le test tva1-2b « aucune mutation : cache intact » contredisait la
  89-7 et est retiré, les autres remettent l'espion à zéro après l'ouverture. Réversible.

### Choix des stories

Les choix de chaque story (numérotés `C-82-<story>-<k>`) sont écrits dans sa fiche, section « Choix autonomes et
questions produit », avec leur réversibilité ; ils ne sont pas recopiés ici pour qu'il n'en existe qu'une source.
Fiches : `82-1-assistant-tva-serveur.md`, `82-1a-…`, `82-1b-…`, `82-2-attributs-de-ligne.md`, `82-2a-…`, `82-2b-…`,
`82-3-recodage-defauts-application.md`, `82-3a-…`, `82-3b-…`, `82-3c-…`, `82-4-recodage-appariement-tva.md`,
`82-4a-…`, `82-4b-…`, `82-5-prestataires-regles-codes.md`, `82-5a-…`, `82-5b-…`, `82-6-solde.md`.

#### Choix de développement de la 82-3a (2026-12-05, agent de développement)

- **C-82-3a-17** — L'indication « sans TVA » des plans s'écrit `"none"` en JSON et `IndicationTva::NoVat` en Rust
  (`#[serde(rename = "none")]`) : une variante nommée `None` masquerait `Option::None` dans les motifs. Sans effet
  sur le comportement ; réversible.
- **C-82-3a-18** — `choisir_code` reconnaît le code du jeu **sans la casse** (`eq_ignore_ascii_case`), comme la
  collation de `vat_codes.code` (un `tva` saisi compte comme `TVA` à l'installation du jeu). Alternative : égalité
  exacte — un code du jeu ressaisi en minuscules perdrait la préférence et céderait au plus petit `id`.
- **C-82-3a-19** — Lot : un compte **archivé** passe directement à `update_in_tx`, sans les contrôles de version et
  de défaut déjà posé de la route, pour rendre `ILLEGAL_STATE_TRANSITION` comme le `PUT` (qui juge l'archivage avant
  la version). Alternative : la version d'abord — un compte archivé entre l'affichage et l'envoi rendrait
  `OPTIMISTIC_LOCK_CONFLICT`, motif moins juste.
- **C-82-3a-20** — `details` des refus par élément : `{ reason }` pour `VALIDATION_ERROR` d'un code (AC-4),
  `{ defaultVatCodeId }` pour `VAT_DEFAULT_ALREADY_SET`, `{ accountId }` pour `VAT_DEFAULT_ON_VAT_ACCOUNT` (comme la
  réponse globale du `PUT`), `null` sinon.
- **C-82-3a-21** — Les deux handlers vivent dans `routes/accounts.rs` (`accounts::list_vat_default_proposals`,
  `accounts::apply_vat_defaults`), nom attendu au registre d'audit ; la lecture de la société dans la transaction
  passe par un `companies::find_by_id_in_tx` neuf (même requête que `find_by_id`), les deux listes par un corps
  générique partagé (`list_by_company_with`). Sans effet sur le comportement.
- **C-82-3a-22** — Page : l'envoi ne part que des **lignes affichées** (le filtre « sans proposition » décoché masque
  les lignes sans proposition, et un code choisi sur une ligne masquée ne part pas). Alternative : tout l'état —
  un défaut posé sur une ligne que l'utilisateur ne voit plus.
- **C-82-3a-23** — Page : `VatCodeSelect` en valeur à sens unique (`value` + `onchoose`), l'état des choix restant
  dans `vat-default-proposals.ts` (fonctions pures) ; la proposition s'affiche par `libelleOption` du code chargé à
  la date du jour. Sans effet sur le comportement.
- **C-82-3b-d1** (développement) — La boucle de lot générique (`vat_recoding::appliquer_lot`) prend un **trait**
  `GesteDeLot<E>` (méthode `appliquer`, `impl Future + Send`) plutôt qu'une fermeture : une fermeture qui emprunte la
  transaction et rend un futur exige une signature à durée de vie d'ordre supérieur illisible. Équivalent permis par la
  fiche (« ou équivalent »), réemployé par l'appariement (82-4). Réversible : refactor interne.
- **C-82-3b-d2** (développement, leçon de la revue P1 de 82-3a, M-1 et M-2) — Écart déclaré à la fiche : les points de
  sauvegarde se nomment par le **rang** de l'élément (`sp_<rang>`), jamais par `entryId` ; identifiants `entryId`,
  `lineId`, `vatCodeId` nuls ou négatifs refusés en `400` de forme avant tout ; la transaction du lot s'ouvre en
  **`READ COMMITTED`** (`kesh_db::pool::begin_read_committed`) — chaque écriture juge le dernier état validé (codes,
  réglages relus par le geste) comme le geste seul ; aucune garde du chemin ne repose sur un verrou d'intervalle.
- **C-82-3b-d3** (développement) — `from` et `to` de la lecture : `Option<NaiveDate>` portant `dates_recues::date_opt`,
  exigés par le handler, qui nomme le paramètre absent (un champ non `Option` absent rend, par `routes::vat::requete`, un
  message générique qui ne nomme rien). La garde des dates les voit comme les autres `date_opt`.
- **C-82-3b-d4** (développement) — Le curseur opaque est l'hexadécimal de `AAAA-MM-JJ:id` (le crate de l'API n'a pas de
  base64). Le client ne l'analyse pas. Réversible.
- **C-82-3b-d5** (développement) — `est_ligne_de_reevaluation` (critère de `has_revaluation_line`, en Rust) vit dans
  `journal_entries.rs`, `pub(crate)`, et sert le geste (82-2a, pas 4) et la liste (DRY) ; `lock_full_in_tx` de 82-2a
  devient `pub(crate)` pour le pas 1 de l'application (la lecture verrouillée du geste, réemployée, non recopiée).
- **C-82-3b-d6** (développement) — Les `details` d'un élément refusé (`FailedRecoding`) viennent de
  `errors::details_d_element`, qui appelle les fonctions de `details` des réponses unitaires (`closed_period_details`,
  `later_fiscal_year_details`, `account_frozen_details`, `unknown_line_details`, `fx_db_refusal`,
  `vat_line_db_refusal`, `vat_recoding_db_refusal`), extraites de leurs réponses — aucune table recopiée.
- **C-82-3b-d7** (revue de code P1, M-1) — Écart à la fiche (AC-3 : taux « mémorisés par couple catégorie-date ») :
  la page lit **une fois** les périodes de taux de toutes les catégories des codes de la société pour l'intervalle de
  ses dates (`vat_rates::periodes_des_categories`, une requête par juridiction, le prédicat de `PorteeTaux::ALaDate`
  lié à `(au, du)`), puis résout chaque date en mémoire (`vat_rates::taux_resolu`, testé égal à
  `find_for_category_at_date` à chaque borne). Le nombre de requêtes d'une page ne croît plus avec ses dates
  distinctes. Alternative écartée : garder la mémoire par date et déclarer la croissance. Réversible : lecture interne.
- **C-82-3b-d8** (revue de code P1, L-1) — Écart à la fiche (AC-4 : réglages « lus une fois sous la sentinelle ») et
  précision de C-82-3b-d2 : les réglages de TVA se **relisent à chaque écriture** du lot (`apply_entry_in_tx`, pas 2),
  au plus près des contrôles de 81-4b que le geste rejoue (`controler_tva_in_tx` relit le statut) ; aucun écrivain de
  `vat_settings` ne prend la sentinelle, une lecture unique pour le lot jugeait les refus du recodage et les contrôles sur
  deux états possibles. Coût : deux requêtes par écriture (200 au plus). Revue P2 (L-4) : la fenêtre se réduit à une écriture, elle ne disparaît pas (`controler_tva_in_tx` relit le statut, `apply_entry_in_tx` les réglages, deux lectures non verrouillées que rien ne lie) ; elle se supprimerait en passant les réglages déjà lus à `controler_tva_in_tx`. Réversible.

#### Choix de développement de la 82-1b (2026-12-06, agent de développement)

- **C-82-1b-13** — `lineVatAmount` reste dans `vat-amount.ts` (et non dans `vat-lines.ts`, comme l'AC-4 le
  prescrivait) : 81-5a (revue de code P1, L-3) l'y avait déjà sorti pour rompre un cycle d'import
  (`vat-lines.ts` ← `fx-lines.ts`) ; ses tests déménagent dans `vat-amount.test.ts`. Sans effet sur le comportement ;
  réversible.
- **C-82-1b-14** — « Insérer les lignes » n'est **pas** `disabled` pendant l'appel : `aria-busy` seul, un second clic
  ignoré par le composant, afin que le focus reste sur le bouton après un refus (un bouton désactivé perd le focus).
  Alternative : `disabled` pendant l'appel, focus rendu après. Réversible.
- **C-82-1b-15** — L'avis « Montant lu comme : … » ne s'affiche qu'après un appel parti **à statut inconnu** (AC-2) :
  à statut connu, le libellé du champ le dit déjà. Réversible.
- **C-82-1b-16** — Les deux tests du formulaire qui codent à la main des lignes **non codées** (81-5a, revue de code
  P1, M-1) restent : le formulaire peut encore les recevoir ; seul le test du codage tardif de l'assistant (81-5a AC-9)
  est retiré. Sans effet sur le comportement.
- **C-82-1b-17** — E2E : chaque cas désigne par l'API les comptes de rôle `VatPayable` et `VatRecoverable` dans les
  paramètres de facturation (le préréglage `with-company` désigne des comptes sans rôle, que la route refuse), et
  les restaure après le cas ; le seed de `kesh-api` n'est pas touché (deux modules). La section « assistant » de
  `journal-entry-vat-codes.spec.ts` (81-5a, lignes insérées sans code) est réécrite sur les lignes codées.
- **C-82-1b-18** — Le texte d'un avertissement de la route en devise : la phrase de la table de 81-5a suivie du code
  ISO entre parenthèses (C-82-1b-10), sans espace insécable. Sans effet sur le calcul.
- **C-82-1b-19** *(revue de code P1, L-3)* — La TVA facturée suit le code **affiché**, choisi ou proposé par le compte :
  une proposition sans catégorie de taux (vente exonérée ou exportée) la masque et l'omet du corps, comme un code
  choisi. L'AC-1 disait « tant que le code n'est pas choisi (proposition), elle reste offerte et la route juge » ; la
  route refuserait à coup sûr (`VAT_ASSISTANT_NO_TAX_LINE`). Sans code affiché (« Aucune »), elle reste offerte.
  Alternative : la lettre de l'AC-1. Réversible.
- **C-82-1b-20** *(revue de code P1, L-4)* — Après l'avis « convention changée », l'assistant tient le statut corrigé
  par la réponse (`statusFromResponse` : assujettissement, méthode, convention) jusqu'au prochain changement de date ou
  de statut ; sélecteur, TVA facturée et libellé le suivent, si bien que le second clic n'envoie rien de caché.
  Cas limite : un code choisi que la nouvelle méthode exclut revient à la proposition, et l'avis s'efface (revue P2,
  L-1). Alternative : tenir le seul libellé et écrire la limite. Réversible.
- **C-82-1b-21** *(revue de code P1, L-1)* — Un cours vide (lecture en cours, aucun cours du mois) n'est pas « invalide » :
  le champ n'est pas marqué, et le bouton porte le motif « Saisissez le cours de la devise. » (clé neuve
  `journal-entries-vat-assistant-fx-rate-missing`, vingt-quatrième clé de la story) ; seul un cours illisible affiche
  « Cours invalide », en région d'alerte. Alternative : rien sous le champ ni à côté du bouton (bouton sans motif relié,
  contre l'AC-3). Réversible.
- **C-82-1b-22** *(revue de code P1, L-5)* — `vatCodes` vide : le sélecteur reste **masqué** (règle « principales
  vides » de l'AC-1), et non réduit à « Aucune » et à la proposition ; la route propose quand même (corps sans
  `vatCodeId`). L'AC-1 se contredisait ; le masquage, déjà codé et testé, est retenu. Réversible.

#### Choix de développement de la 82-5b (2026-12-06, agent de développement)

- **C-82-5b-1** — `CONFIGURATION_REQUIRED` sans `details` de TVA reconnus (`role` autre que `VatPayable` /
  `VatRecoverable`, ou absent) garde le **repli existant** de `failedProposalLabel` (« Refus non reconnu (code) ») ;
  le test `failed-proposal-label.test.ts` tient donc **66** codes à libellé sans `details` (`EXPECTED_KEYS`) et le
  module en déclare **67** (le 67ᵉ, `CONFIGURATION_REQUIRED`, ne se libelle qu'avec ses `details`). Sans effet sur un
  refus de TVA (82-5a pose toujours `role` et `reason`). Réversible.
- **C-82-5b-2** — Les refus de fond d'une écriture codée libellés sont **onze** : les dix de 81-4b et le rang 6 bis de
  81-1c (`VAT_TAX_LINE_JURISDICTION_MISMATCH`), que `vat_line_db_refusal` peut rendre à l'acceptation ;
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED` n'en est pas (l'acceptation n'écrit jamais de rôle différé). Réversible.
- **C-82-5b-3** — Les avertissements des acceptées s'affichent par un composant partagé, `VatAcceptWarnings.svelte`
  (feature `provider`), employé par la page commune et par les propositions du rapprochement (DRY) ; le lien vers
  l'écriture est la clé `provider-vat-warning-entry-link` (« Voir l'écriture »), l'écriture étant la première de
  l'acceptée (`journalEntryIds[0]` ; une proposition codable n'en écrit qu'une). Sans effet sur le comportement.
- **C-82-5b-4** — Rapprochement bancaire et page commune des prestataires : la liste des codes et les inscriptions se
  lisent **en même temps** que les propositions (la revue), sans les retarder (posées à leur arrivée, sous la garde de
  génération) ; jusqu'à leur arrivée, aucun sélecteur n'est offert. Un `await` de plus dans `load()` décalait les
  bilans des règlements groupés de la 48-14 (un test de cette story rougissait), et une lecture en suspens aurait
  retenu la revue. Sans effet sur ce qui est envoyé. Réversible.
- **C-82-5b-5** — Proposition **sans** `vat` : « Aucune » choisie ne montre rien (l'écran d'une société sans défaut
  ne change pas) ; un code choisi montre « TVA calculée à l'acceptation ». Réversible (affichage).
- **C-82-5b-6** — « au cours du mois du paiement » ne s'écrit que sous une ligne qui affiche un montant CHF (ligne de
  TVA ou part non déductible), d'un `fee` ou d'une `rule` en devise. Réversible (affichage).
- **C-82-5b-7** — E2E : chaque cas crée des comptes neufs, à numéro unique, qui portent le défaut (vente, achat), au
  lieu de poser puis d'effacer le défaut d'un compte du préréglage ; l'état TVA de la société (inscription, année,
  désignations) est rétabli dans le `finally`. Écart à la lettre de l'AC-8 (« défaut effacé ») sans effet : aucun
  compte partagé n'est touché. Réversible.
- **C-82-5b-8** — E2E et captures : les états de l'AC-7 qui exigeraient de reproduire leur cause en base (taux absent,
  compte non désigné, TDFN, transaction en EUR, contrepartie en EUR, paiement groupé de Wise, liste illisible) se
  montrent sur une **revue simulée** (`provider-vat-review.spec.ts`, `page.route`), écran réel ; l'aller-retour réel
  (revue, acceptation, écriture lue par l'API, `vatCodeId` à travers HTTP, `null` compris) est dans
  `reconciliation-vat-rule.spec.ts` (rapprochement : vente codée, « Aucune », achat sans choix ; PayPal CHF : achat,
  code choisi). Réversible.

#### Choix de développement de la 82-3c (2026-12-06, agent de développement)

- **C-82-3c-17** — `etatEcriture(entry, role, choix?)` lit, **quand `choix` est donné**, les propositions dans
  `entry.lines` (champ facultatif ajouté au type d'entrée, `LigneProposee`) pour savoir si un code a été changé ;
  `EcritureJugee` reste sans `proposal` (AC-1 bis). Sans `choix`, le refus à blanc ne se libère jamais (82-4b).
  Alternative : un troisième paramètre booléen « code changé » calculé par l'appelant (deux sources de la même
  règle). Réversible : fonction pure.
- **C-82-3c-18** — Les nombres suivent un deux-points (« Écritures recodées : N · refusées : M », « Lignes
  sélectionnées : N · écritures : M · dont avec avertissement : K », « Lignes sans code dans cette période : N ») :
  le dictionnaire du frontend résout sans arguments Fluent, et un sélecteur de pluriel y tomberait toujours sur sa
  branche par défaut. Alternative : deux clés plates par phrase (patron de 36-16a), quatorze clés de plus.
  Réversible : textes.
- **C-82-3c-19** — Tous les onglets de la coque restent **montés**, seul l'actif visible (`hidden`) : la page et la
  sélection d'un onglet survivent à un changement d'onglet, et le vidage des résultats de l'autre onglet après une
  application a un objet. Alternative : démonter l'onglet inactif (sa page se perd à chaque changement). Réversible.
- **C-82-3c-20** — « Réessayer » relance `charger(date)` (`CodesParDate.reessayer`) et non `recharger()` du chargeur
  de 81-1d : sans liste reçue, `recharger()` relance à la date du jour de Zurich, non à celle de l'écriture
  (`vat-codes-at-date.svelte.ts`). Écart à la lettre de l'AC-3, même intention. Réversible.
- **C-82-3c-21** — La confirmation d'un changement de page à sélection non vide est un **bandeau** sous la pagination
  (« La sélection de cette page sera perdue. Changer de page ? »), non `window.confirm` (testable, traduit).
- **C-82-3c-22** — Les motifs de TVA de `motifRefus` portent le rang dans leur phrase (« Ligne { $line } : … »,
  « Groupe { $group }, ligne { $line } : … ») ; `VAT_CODE_NOT_REGISTERED` (`year_not_set`) et
  `VAT_RECODING_BEFORE_FIRST_YEAR` (année `null`) ont chacun une ligne de variante dans la même table, sous le même
  gabarit. Le message de `firstAssessedYear: null` (AC-2) réemploie cette ligne (une seule phrase).
- **C-82-3c-23** — Une page vide affiche toujours le lien « Proposer les codes par défaut des comptes » (82-3a) :
  l'écran ne peut pas savoir si la liste est vide faute de défauts. Réversible.
- **C-82-3c-24** — La sous-section du manuel « Recoder la TVA des écritures existantes » se place avant
  « Numérotation » : la sous-section de 82-2 (« Modifier les attributs d'une écriture ») n'existe pas encore
  (82-2b non livrée) ; à replacer après elle à l'intégration de 82-2b. *(Annoté le 2026-12-06, reprise de l'epic
  dans la branche de 82-3c avant la remédiation de la revue P1 : replacée après « Modifier les attributs d'une
  écriture ».)*

#### Choix de la revue de code P1 de la 82-3c (2026-12-06, agent de remédiation)

- **C-82-3c-25** *(L2)* — « Réessayer » reste **un bouton par écriture, au-dessus de son tableau de lignes**, et non
  sous chaque sélecteur (l'AC-3 dit « un par écriture sous son sélecteur ») : une écriture a plusieurs sélecteurs,
  tous chargés à la même date ; un bouton par ligne répéterait le même geste. Nom accessible propre à l'écriture.
  Réversible : un déplacement dans `VatRecodingEntry.svelte`.
- **C-82-3c-26** *(L6)* — `VatRecodingLinesTab.svelte` est **exempté** de la garde `fx-account-filter-inventory`
  (commentaire `fx-filtre-comptes : exempté — …`) : le recodage porte sur des écritures passées, une ligne d'un compte
  en devise s'y recode comme une autre, et la même liste entière fournit le type du compte au sélecteur de code.
  Alternative : filtrer les comptes en devise (des lignes sans code resteraient hors d'atteinte). Réversible.
- **C-82-3c-27** *(L3)* — Après « Confirmer et réessayer », le compte rendu **cumule** l'envoi initial et le rejeu
  (`cumulerRapports`) : écritures recodées des deux envois, refus rejoués remplacés par le résultat du rejeu, paire
  plus signalée « d'un seul côté » si l'autre côté a été recodé à l'un ou l'autre envoi ; erreurs (globale, réponse
  perdue) celles du rejeu. `Rapport` porte pour cela `idsRecodes` et l'identifiant du partenaire des paires.
  Alternative : un second compte rendu « rejeu : … ». Réversible.
- **C-82-3c-28** *(M1)* — L'onglet prend à « Afficher » (et au choix de la taille) un **instantané non réactif du
  filtre** `{ from, to, accountIds, limit }` ; page suivante, précédente, taille et relecture le réemploient. La pile,
  la taille et l'instantané ne se posent qu'**après le succès** du chargement ; un refus de borne à « Afficher » vide
  la page affichée (elle ne vaut plus pour la période saisie). Un filtre modifié sans « Afficher » ne change donc la
  page qu'à « Afficher ». Réversible.
- **C-82-3c-29** *(L4, L1, L10)* — `LibellesRapport` porte aussi `ligne(numero, motif)` et `rejeu()` : 82-4b les
  fournit comme les trois autres (changement de contrat avant le réemploi). Refus à blanc sous un verrou : pour un
  Comptable, le motif seul puis la phrase du verrou (changer le code ne libère rien) ; pour un Administrateur, la phrase
  du refus à blanc et la pastille « à confirmer ». Un verdict `refused` sans cause (non attendu du serveur) affiche le
  code du verdict, comme une cause inconnue affiche son code. Le compte rendu s'annonce par une région vivante
  (`role="status"`) tenue par la coque, toujours montée.
- **C-82-3c-30** *(revue P2, L1 à L3)* — Précise C-82-3c-27 : le cumul ne retire un refus rejoué que si le rejeu l'a
  **traité** (recodé ou refusé de nouveau) ; une écriture rejouée restée sans réponse (lot en erreur globale, réponse
  perdue, lot non envoyé) garde son refus d'origine et « Confirmer et réessayer ». Alternative : la compter à part
  (« non envoyée »). « Recoder la sélection » est désactivé pendant un chargement de page (la relecture qui suit
  l'application serait sinon ignorée) et « Afficher » pendant un envoi (le compte rendu lit les numéros de la page
  envoyée). Alternative : mettre la relecture en file, figer les numéros à l'envoi. Réversible.
- **C-82-3c-31** *(revue P5, L1, orchestrateur)* — Une réponse perdue au rejeu n'est dite que jusqu'au rejeu suivant ;
  si ce lot avait été appliqué, le rejeu suivant le refuse pour version périmée et le résumé ne le compte pas comme
  recodé. Comportement assumé et dit au manuel (relire la page pour vérifier). Alternative écartée : garder collante la
  seule réponse perdue d'un rejeu (complique le modèle tout juste stabilisé). Réversible.

#### Choix de développement de la 82-2b (2026-12-06, agent de développement)

- **C-82-2b-1** — Rôle et groupe dérivés au choix d'un code par `applyCode` de `vat-lines.ts` (81-5a), qui appelle
  `groupFor` et efface, comme au formulaire, la base déclarée d'un groupe que rejoint une base (C-0-12), plutôt que
  par `groupFor` seul. Alternative : `groupFor` seul, le dialogue gardant une base déclarée que le formulaire
  efface. Réversible : un appel.
- **C-82-2b-2** — Le rôle affiché reprend la colonne de la fiche (81-5a) : « TVA » pour une ligne `tax`, **rien**
  pour une base (la colonne n'a pas de libellé « Base ») ; le groupe s'affiche par une clé neuve « Groupe { $group } ».
  Alternative : une clé « Base » (seconde clé de rôle, que la fiche excluait). Réversible : une clé.
- **C-82-2b-3** — Deux listes de codes : la liste non datée de la fiche (81-5a) pour le prédicat du bouton, le
  chargeur daté `CodesALaDate` du dialogue (à la date de l'écriture) pour les cellules — le prédicat ne lit que
  `active`, que la liste datée n'apporterait pas mieux (T0, L6). Alternative : un chargeur daté pour les deux
  (un appel de plus à l'ouverture de chaque fiche). Réversible.
- **C-82-2b-4** — `registrationOfStatus` extrait dans `vat-code-visibility.ts` et réemployé par `VatEntry` (81-5a),
  la fiche et le dialogue (DRY ; sans effet sur le formulaire).
- **C-82-2b-5** — Base déclarée : champ affiché sur **toute** ligne `tax` codée du dialogue (le formulaire ne la
  montre que sans base dans le groupe) — le dialogue corrige une donnée relue, qu'il doit montrer. Réversible.
- **C-82-2b-6** — Dialogue en blocs par ligne (compte, débit, crédit, puis cellules), non en tableau : aucun
  conteneur à `overflow` propre, la liste du sélecteur défile avec `Dialog.Content`. Sans effet sur le comportement.
- **C-82-2b-7** — Projets : `listProjects(true)`, proposés les non archivés plus le projet actuel archivé de la ligne
  (règle de `ProjectReassignDialog`).
- **C-82-2b-8** — Capture « exercice clos » de l'E2E : réponse du `GET` simulée dans le navigateur (`page.route`),
  comme la 36-16a — clore un exercice demande un bilan sur une base partagée ; le refus réel est éprouvé par 82-2a.
- **C-82-2b-9** — Les phrases de l'écran disent « comptes analytiques », non « projets » (la fiche écrivait
  « projets ») : la garde `vocabulaire-analytique.test.ts` (CR #1161) interdit « projet » dans le frontend ; la
  phrase `journal-entries-line-attributes-remaining` devient « (code TVA, base déclarée, libellé, comptes
  analytiques) ». Sans effet sur le comportement ; réversible.
- **C-82-2b-10** — Sur tout compte de TVA (rôle `tax` **ou différé**), le sélecteur de code n'a pas de type de compte
  (`isVatAccountRole`, extension de C-82-2-34 aux rôles différés) : sinon le seul code porté d'une ligne différée
  tombait sous « Autres codes… ». Réversible : une prop.

#### Choix de développement de la 82-4a (2026-12-06, agent de développement)

- **C-82-4a-15** — **Comptes de TVA étrangers** (81-1c, après la fiche) : les lignes sans code sur un compte de TVA
  étrangère sont listées comme les autres (les six rôles de `is_vat_account`) ; la compatibilité de genre suit la
  juridiction du code, comme les rangs 6 et 6 bis de 81-4b (vente `CH` ↔ `VatPayable`, vente étrangère ↔
  `ForeignVatPayable`, achat de même ; part déductible aussi sur `ForeignVatRecoverable`). Alternative : exclure
  les comptes étrangers de la liste. Réversible : un prédicat.
- **C-82-4a-16** — **Dates de la lecture** par `dates_recues::date_opt`, exigées par le handler qui nomme le
  paramètre absent : c'est la forme **réelle** de 82-3b (`RecodingLinesQuery`), que la fiche décrivait par
  `dates_recues::date`. Même garde, mêmes refus. Réversible.
- **C-82-4a-17** — **Un seul geste de lot** : `GesteRecodage` (contexte et sentinelle préparés une fois) implémente
  aussi `GesteDeLot<ElementAppariement>` ; pas de second type de geste. Sans effet sur le comportement.
- **C-82-4a-18** — **Projection commune extraite** (C-82-4a-2) : `selectionner` (borne, `COUNT`, page, curseur),
  `ContextePage` / `lire_contexte` / `prendre` (en-têtes, lignes, comptes, paires contre-passées, gels en lot, codes,
  taux), `entree_du_compte`, `taux_de_codes` dans `kesh-db` ; `EnteteEcritureResponse` et `LigneEcritureResponse`
  aplaties (`#[serde(flatten)]`) dans `kesh-api`. Le recodage de 82-3b les emploie, JSON et tests inchangés.
- **C-82-4a-19** — **Preuve dynamique du rejeu** dans `vat_pairing_e2e.rs` (`interblocage_rejoue`), comme 82-3b
  dans `vat_recoding_e2e.rs`, plutôt que dans `rejeu_interblocage_e2e.rs` que la fiche nommait. Réversible.
- **C-82-4a-20** — **`RATE_MISSING`** : un ensemble de genre compatible dont la catégorie n'a pas de taux à la date
  suffit (le sens n'est pas exigé) ; le taux manquant est la cause à corriger en premier. Réversible. Limite (revue
  de code P1, L3 ; Q-82-4a-6) : `RATE_MISSING` ne vaut que si aucun ensemble ne concorde — un ensemble sans taux
  n'empêche pas la paire d'un autre ensemble concordant.
- **C-82-4a-21** — `tva_attendue` existait déjà (81-4b) : réemployée ; seule `tolerance_tva` est extraite, et
  l'avertissement réécrit sur elle (C-82-4a-3).
- **C-82-4b-14** *(développement)* — **Préfixe des identifiants** du filtre de période et de la pagination de 82-3c
  (`prefixe`, défaut `vat-recoding`) : les onglets restent tous montés (C-82-3c-19), deux filtres portaient les mêmes
  `id` HTML et `data-testid`. L'onglet passe `vat-recoding-pairing`. Compté comme la retouche (f) n° 1 de C-82-4b-2, la
  table d'onglets étant déjà substituable (propriété `onglets`). Alternative : ne monter que l'onglet actif — contraire à
  C-82-3c-19. Réversible.
- **C-82-4b-15** *(développement)* — **`VAT_PAIRING_NO_LONGER_MATCHES` a deux clés** sous le gabarit de `motifRefus` :
  `pairing-no-longer-matches` (« Ligne de TVA { $line } : … ») et sa variante `…-no-line` (ligne absente de l'aperçu),
  choisie par `motifDe` comme les variantes de 82-3c. La fiche disait « la cardinalité monte d'une unité » : elle monte
  de deux. Alternative : une seule phrase sans rang — l'AC-4 exige le rang quand il est connu. Réversible.
- **C-82-4b-16** *(développement)* — **« Relancez l'affichage » dans l'onglet de l'appariement seul** : l'onglet
  « Lignes sans code » de 82-3c est vidé sans phrase (comportement de 82-3c inchangé, au plus deux retouches). Phrase de
  l'appariement : « Des écritures ont été recodées dans l'autre onglet : relancez l'affichage. » Réversible.
- **C-82-4b-17** *(développement)* — **Envoi de la coque élargi par les types seuls** (`CorpsLot`, `ElementAccepte`,
  `ReponseLot`, `DemandeApplication<C>`, `appliquer` générique, `construireRapport` générique et son paramètre
  `avertir`) : aucun changement de comportement ; l'en-tête de `vat-recoding-envoi.ts` le disait déjà générique.
- **C-82-4b-18** *(développement)* — **Montants d'une paire** : la TVA (débit ou crédit de la ligne de TVA) et la somme
  des bases citées, au format suisse ; la mention « la base recevra aussi ce code » nomme les rangs des bases à coder.
  Affichage seul. Réversible.
- **C-82-4b-19** *(développement)* — **Scénario E2E ambigu** : une ligne de TVA et deux charges de codes distincts au
  même taux (patron du test serveur `deux_codes_au_meme_taux_ambigu` de 82-4a), plutôt que deux lignes de TVA égales,
  dont la raison (ambiguë ou plusieurs codes) dépend de l'ordre de lecture. Réversible (test seul).
- **C-82-4b-20** *(revue de code P1, M1 ; remplace C-82-4b-16)* — **La coque dit l'onglet périmé, pour les deux
  onglets** : elle tient les onglets dont l'affichage a été demandé depuis leur dernière remise (envoi du formulaire de
  filtres, qui remonte au panneau, ou application) ; une application vide les autres et marque périmés ceux qui
  montraient des résultats ; la coque rend la phrase (`vat-recoding-stale`, texte neutre « Des écritures ont été
  modifiées dans l'autre onglet : relancez l'affichage. ») au-dessus du panneau, jusqu'à la prochaine demande
  d'affichage. L'onglet de 82-3c n'est pas retouché ; celui de l'appariement abandonne sa phrase propre.
  Alternatives : un rappel de chargement passé à l'onglet (troisième retouche de 82-3c) ; une question produit.
  Réversible.
- **C-82-4b-21** *(revue de code P1, L1)* — **Décocher un lien décoche sa jumelle** de la contre-passation (même rang,
  même code, si elle est sur la page et sélectionnable) : la paire part toujours des deux côtés, comme cocher la coche
  déjà. Écart assumé à 82-3c (« décocher ne propage pas ») : à 82-3c, les deux lignes portent chacune un code choisi ;
  ici, cocher propage déjà, si bien que décocher sans propager laissait partir un seul côté sans phrase. Alternative :
  la phrase de la jumelle manquante quand la jumelle existe sans être cochée. Réversible.
- **C-82-4b-22** *(revue de code P1, L5)* — **Le lien de la raison `VAT_LINE_TO_PAIR` passe par le chemin de la
  barre** (`allerALaVue` de `vat-recoding-ecran.ts`, commun à la coque) : `goto` sans défilement ni perte du focus,
  `vue` posée sur l'URL courante, puis focus sur le bouton de l'onglet ; le `href` reste pour l'ouverture dans un
  nouvel onglet du navigateur. Réversible.

#### Choix de développement de la 82-6 (2026-12-07, agent de développement)

- **C-82-6-5** — `VatAssistant.svelte` lit `invoicedVatHiddenCause` (une seule évaluation, d'où l'avis et
  `invoicedShown = cause === null`) ; `invoicedVatOffered` reste exportée, réécrite sur elle (AC-3.1), et garde ses
  tests, sans appelant de production. Alternative : appeler les deux fonctions dans le composant. Sans effet sur le
  comportement ; réversible.
- **C-82-6-6** — `avisDuStatut(vat, nonChoisi)` délègue à une fonction jumelle `avisDuStatutNonChoisi` (trois textes)
  plutôt que d'entrelacer les deux jeux de textes dans une seule fonction. Sans effet sur le comportement.
- **C-82-6-7** — E2E de l'AC-2 : l'état « liste en vol » se tient en retenant la réponse de `GET /vat-settings`
  (`page.route` … `route.fallback()`), codes et inscriptions arrivant ensemble (`ProviderReviewPage.svelte:316-326`) ;
  capture prise dans cet état. Sans effet sur le produit.
- **C-82-6-8** — L'avis de l'AC-3 prend le style des avis de la revue des prestataires (bordure et fond ambrés,
  `role="status"`), à la place du champ masqué. Réversible : une classe.

#### Choix de la revue de code P1 de la 82-6 (2026-12-07, agent de remédiation)

- **C-82-6-9** — L1 : `invoicedVatOffered`, sans appelant de production, est retirée ; ses cas passent au test de
  `invoicedVatHiddenCause` (`null` = offerte). Remplace la seconde moitié de C-82-6-5. Sans effet sur le comportement ;
  réversible.
- **C-82-6-10** — L4 : en forme `proposal-unchosen`, code absent de la liste **lue** (impossible à choisir), l'avis du
  statut (« ce code serait refusé tant que… ») ne se dit plus ; seul reste « non offert ; rechargez la revue ».
  Liste en vol : il se dit (le code peut devenir offert). Alternative écartée : trois textes de plus sans la clause
  « serait refusé » (douze traductions pour une information sans effet : un code non offert n'est pas écrit, et
  l'avis sur le taux ou le compte n'influe pas sur l'issue ; revue P2, L-P2-2). Écart à la
  lettre de l'AC-1.4, qui gardait l'avis en tête. Réversible : une condition.
- **C-82-6-11** — L5 : la région `role="status"` de l'avis de l'Assistant TVA est montée vide avec le panneau, et
  sort du flux de la grille tant qu'elle est vide (`sr-only`) ; l'avis s'y insère. Réversible.

## Questions produit

- **Q-82-0-1** — Publier les Epics 81 et 82 dans la même release (conception § 13, question 13) ? La préparation le
  suppose possible : 82 est sans migration et ne se publie pas sans 81.
- **Q-82-0-2** — Ordre des Epics 82 et 88 : 82-2 a besoin de `edit_permission` (88-2). Faut-il fusionner l'Epic 88
  avant 82 dans `main`, ou fusionner `epic/tva-8-gels` dans la branche de l'Epic 82 au démarrage de 82-2 ?
- **Q-82-0-3** — Dérogation à la borne de six stories : douze stories (onze filles et la solde), par découpage
  préventif, comme pour l'Epic 81.
- **Q-82-0-4** (fusion de la v0.25.0, C-82-0-18) — Un article dont le taux est **échu** (date de fin passée) suit
  désormais la présentation de la 89-7, dont l'avis dit « a été désactivé » et la marque « Taux désactivé » : faut-il
  un texte qui couvre aussi l'échéance (« n'est plus en vigueur »), dans les quatre locales, à l'écran et à l'E2E ?
  La préparation garde les textes publiés de la 89-7 ; le manuel dit « désactivé (ou échu) ».

### Questions produit des fiches (la préparation suit la proposition de la conception ou de la fiche)

- **Q-82-1b-3** — L'assistant *Vente* écrit une TVA due au grand livre que l'ancien rapport TVA (tiré des factures
  validées) ne compte pas, jusqu'à TVA-3 : livrer avec cette limite écrite (proposition suivie), masquer *Vente*
  jusqu'à TVA-3, ou publier TVA-2 et TVA-3 ensemble ? *(Résolue le 2026-12-05 : le mainteneur publie les Epics 81, 82
  et 83 ensemble ; aucune note de limite n'est écrite.)*
- **Q-82-1-1** — Changer le mode TTC/HT pour une seule saisie ? Proposition suivie : non.
- **Q-82-1-2** — Le bouton « Ajouter la ligne de TVA » de 81-5a doit-il aussi passer par le serveur ? Proposition : non dans 82-1.
- **Q-82-1-3** — Contrepartie par défaut d'une vente au comptant ? Proposition : non, champ libre.
- **Q-82-1a-1** — En mode reçu, avertir quand la contrepartie est un débiteur ou un créancier ? Proposition : non, à reprendre en TVA-7.
- **Q-82-2-1** — Recouvrement avec l'Epic 51 (48-2a, réimputation d'une écriture manuelle) : 48-2a appellerait `apply_in_tx`.
- **Q-82-2-2** — `classify_update` (88-2) apprendra `VatAttributes` au raccord des Epics 88 et 81 (81-4a), non dans 82-2.
- **Q-82-2-3** — Une écriture et sa contre-passation se recodent dans le même lot (suivi par 82-3c et 82-4b).
- **Q-82-2-4** / **Q-82-3b-4** — Exercice clos : attributs de TVA refusés, recodage après réouverture (conception § 7.2).
- **Q-82-2-6** / **Q-82-4a-2** (pour l'Epic 81) — 81-4b livrerait-elle elle-même la fonction de contrôle de TVA réemployable et l'attendu de son avertissement en fonctions pures ?
- **Q-82-3-1** / **Q-82-3a-2** — Lecture comptable des indications `vatDefault` des plans livrés (cotisations → 230, 3800/3805, 6950, 8000, 5800, loyers, formation) à confirmer.
- **Q-82-3b-1** — TVA-5 recopiera-t-elle sur les lignes des factures validées le code posé sur leur écriture ?
- **Q-82-3b-2** — Audit de lot en plus des entrées par écriture ? Proposition : non.
- **Q-82-3b-3** / **Q-82-4a-3** / **Q-82-4a-4** — Factures à plusieurs taux sur un même compte, factures de nombreuses lignes, une TVA pour deux codes : restent à corriger à la main ou « à rattacher », renvoi à TVA-5.
- **Q-82-3b-5** — Recodage d'une année en mode reçu : refusé jusqu'à TVA-7.
- **Q-82-3c-1** — Filtre « masquer les écritures non recodables » ? Proposition : non.
- **Q-82-3c-3** — Le libellé d'un code porte le taux à la date dans le recodage (82-3c, 82-4b : chargeurs par date)
  et ne le porte pas dans la revue des prestataires (82-5b : liste lue sans date). Aligner les écrans ? Proposition :
  non ; le repli « un chargeur par année » reste ouvert aux deux.
- **Q-82-4a-5** — Lignes sans TVA d'une écriture appariée (vente exonérée sur un autre compte) : laissées au recodage de 82-3.
- **Q-82-4a-6** (revue de code P1 de 82-4a, L3) — `RATE_MISSING` n'est rendu que si **aucun** ensemble ne concorde :
  une ligne de TVA qui concorde avec un seul ensemble s'apparie même si un autre ensemble compatible a été écarté
  faute de taux à la date (il n'a pas été évalué). Faut-il rendre `RATE_MISSING` dès qu'un ensemble compatible de même
  sens manque de taux ? Proposition suivie : non, la lettre de l'AC-1 (« aucun ensemble ne concorde ») — le risque d'un
  faux lien est faible (un ensemble sans taux est d'une autre catégorie ou juridiction, donc d'un autre taux que
  l'ensemble concordant) ; limite écrite à côté de C-82-4a-20. Réversible (une garde de plus au pas 6).
- **Q-82-4b-2** — Rattachement manuel dans l'onglet d'appariement, plus tard ? Proposition : non (le dialogue de 82-2b y pourvoit).
- **Q-82-5-1** — Impôt sur les acquisitions des services étrangers payés par un prestataire : non codé automatiquement.
- **Q-82-5-2** — #1605 reste ouverte après 82-5 et se ferme en TVA-3.1.
- **Q-82-5-21** — Un client d'API qui accepte une proposition sans `vatCodeId` reçoit le codage proposé par le serveur (changement de comportement pour les clients d'API, écrit aux notes de version) ; alternative : absent = sans code.
- **Q-82-5-23** — Champ `vatAmount` (TVA facturée, lue de la pièce) au corps d'acceptation ? Proposition : non dans 82-5.

### Issues à ouvrir (relevées par les fiches, « on trace toujours »)

- Rapprochement manuel et éclatement : proposer le code et la ligne de TVA comme 82-5 (fiche mère 82-5).
- Règlements groupés : coder la ligne d'écart et celle des frais de rappel (fiche 82-5a).
- Manuel utilisateur, `annexes.tex` (« Nouveautés de la version 0.3.0 ») : la ligne de l'assistant prête à la 0.3.0
  la saisie des ventes (ajoutée par 82-1b) et la section dit encore « le taux de la dette fiscale nette reste à venir »,
  faux depuis l'Epic 81 (revue de code P1 de 82-1b, L-11).
- Assistant TVA : un montant d'au moins 10¹² passe la lecture de l'écran et revient de la route en
  `VALIDATION_ERROR` « amount : dépasse 1 000 000 000 000 », nom de champ technique et texte français dans toutes les
  locales (revue de code P1 de 82-1b, remarque hors périmètre ; 82-1a).

- Assistant TVA : une TVA facturée tapée avant l'arrivée d'une proposition de code sans catégorie de taux disparaît
  de l'écran sans avis (elle n'est pas envoyée ; aucune écriture faussée). Dire pourquoi le champ disparaît, ou garder
  la valeur saisie (revue de code P2 de 82-1b, L-2). P4, `bug`.
- Revue des prestataires (82-5b, revue P2, L1) : en forme `proposal-unchosen`, l'avis de statut dit « l'acceptation
  sera refusée » alors qu'un corps `vatCodeId: null` passe sans code ; dire que la ligne s'écrira sans TVA. P4, `bug`
  (candidate à la story de solde 82-6).
- Revue des prestataires (82-5b, revue P2, L3) : pendant le chargement de la liste des codes, « choisissez ce code
  pour l'écrire » s'affiche avant que le sélecteur soit offert. P4, `bug` (candidate à la story de solde 82-6).
- **82-6** prend les trois entrées ci-dessus (82-1b P2 L-2 ; 82-5b P2 L1 et L3) : ne pas les ouvrir en issue.
- Garde `fx-filtre-comptes` : une exemption couvre tout le fichier au lieu d'une déclaration
  (`fx-account-filter-inventory.test.ts:56-59`) ; rattacher l'exemption à la déclaration qui la suit. P3,
  `technical-debt` (82-5b, revue P1, L6).
- Recodage de la TVA, onglets (82-4b, revue P2, L-P2-1 et L-P2-3) : la phrase « relancez l'affichage » peut s'afficher
  sur un onglet dont le chargement avait échoué, et elle n'est pas annoncée à l'ouverture de l'onglet (région de statut
  dans un panneau masqué). P4, `bug`.
- Recodage de la TVA, onglets (82-4b, revue P2, L-P2-2) : un chargement encore en vol quand l'autre onglet applique
  peut afficher les résultats tardifs avec la phrase « périmé ». P4, `bug`.
- E2E `bank-import.spec.ts:130` (gate de fin d'epic, 2026-12-07) : rouge deux fois de suite, au run complet et seul ;
  `rowsBefore` se compte avant que la liste des imports soit chargée (0, puis la ligne du test précédent apparaît).
  Aucun fichier de l'import bancaire n'est touché par l'Epic 82 (`git diff origin/main...HEAD` vide sur ce périmètre).
  P3, `technical-debt` (test défaillant).
- E2E de connexion sporadique (`page.goto('/login')` interrompu par `/login?reason=…`), vu sur
  `vat-assistant.spec.ts:373` après la fusion de la v0.25.1, vert au run complet et aux gates d'intégration. P3,
  `technical-debt`.
