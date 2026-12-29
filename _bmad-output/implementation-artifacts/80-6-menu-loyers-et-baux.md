# Story 80-6 : le menu « Loyers et baux » et le réglage qui l'affiche

Status: done (close le 2026-12-27)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `story/80-4-fiches` à `124fbcbbb`. Sources : la
décision du Project Lead du 2026-12-26, le fichier d'epic, les fiches 80-4a, 80-4b, 80-4c, 80-4c-bis et 80-5b (dont l'écran est depuis la 80-5c), la charte
d'interface (NA1 à NA9, TE10, EP4), le code relu à cette tête.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (décision du Project Lead du
2026-12-26 : la 0.30.0 est une release de TVA seule ; numéro provisoire jusqu'au tag).

**Deux lots, livrables l'un sans l'autre dans cet ordre** :

| | **Lot A — le menu** | **Lot B — la case** |
|---|---|---|
| Livre | le groupe « Loyers et baux », toujours visible | le réglage de la société qui l'affiche ou le cache |
| Migration, serveur | aucun | une migration, une route |
| Branche | `story/80-6-menu-loyers-et-baux` | `story/80-6b-reglage-loyers-et-baux` |
| Dépend de | rien : l'écran `/leases` existe | lot A et 80-4c ; se développe dès la fusion de la 80-4c, sans attendre la 80-4c-bis |
| Bloque | **80-4c (T2)**, 80-4c-bis, 80-5c | rien ; se termine avant la 80-3 |

## Ce qui est déjà décidé (Project Lead, 2026-12-26)

- **D1 — Un quatrième groupe du menu, « Loyers et baux »** : *Baux*, la liste actuelle ; *Immeubles* (80-4c) ; *Loyers du
  mois* (80-5c) ; plus tard les acomptes et le décompte de charges.
- **D2 — L'entrée « Factures récurrentes » du groupe « Quotidien » disparaît** : elle ne mène qu'aux baux.
- **D3 — Chaque entrée arrive avec la story qui livre son écran.** Jamais d'entrée vers une page absente : cette story ne
  pose que *Baux*.
- **D4 — Un réglage par société, « Gérer des loyers et des baux »**, dans les paramètres, réservé à l'administrateur,
  **décoché au départ**.
- **D5 — Le décocher cache le menu, et rien d'autre** : rien n'est effacé, les factures restent dans *Factures*, le
  rapprochement ne change pas.
- **D6 — Kesh ne prépare aucune facture sans un geste de l'utilisateur**, case cochée ou non.
- **D7 — Si la case retarde la release, le menu sort sans elle.**
- **D8 — Une seule story, en deux lots** fusionnés séparément (Q1, tranchée).
- **D9 — L'ordre des entrées** : *Baux*, *Loyers du mois*, *Immeubles* (Q3, tranchée).
- **D10 — Lecture du réglage en échec** : le menu reste caché jusqu'au rechargement ; le manuel le dit.
- **D11 — La case ne s'annonce pas à l'écran** : le manuel et les notes de version suffisent.

## Story

En tant que bailleur,
je veux trouver au même endroit du menu tout ce qui touche à mes loyers et à mes baux, et ne pas voir ce groupe si ma
société ne loue rien,
afin d'aller droit à l'écran qu'il me faut, sans encombrer le menu des autres.

## État des lieux (relu au code le 2026-12-26, `124fbcbbb`)

### Le menu

- `frontend/src/routes/(app)/+layout.svelte` : `navGroups`, constante de trois groupes (`quotidien`, douze entrées ;
  `mensuel` ; `administration`), avec `items`, `comptableOnly`, `adminOnly`. L'entrée `nav-recurring-invoices` mène à
  `/leases`. **Aucun groupe n'est conditionnel.** `findGroupKeyForPath` compare l'adresse **exacte** : une fiche
  (`/leases/3`) n'ouvre aucun groupe d'office (#1785, #1881).
- `frontend/src/lib/shared/utils/sidebar-accordion.ts` : fonctions pures, qui reçoivent la liste des clés ; une clé
  neuve n'y demande rien. Une clé absente de `LEGACY_DEFAULTS` vaut « fermée ».
- Gardes qui énumèrent le menu : `lib/shared/i18n-replis-objets.test.ts` (`COUPLES_ATTENDUS = 49`),
  `lib/shared/i18n-keys.test.ts` (`FAMILLES_RESOLUES['nav-']`), `routes/(app)/layout-i18n.test.ts` (coque simulée, dont
  `companyIdentity`), `tests/e2e/sidebar-navigation.spec.ts` (`GROUP_KEYS`, `QUOTIDIEN`, `ENTREES`, relevés lus **par
  position** dans l'oracle de #851).
- `tests/e2e/leases.spec.ts` clique dix-huit fois sur `nav-link-leases`, visible d'office parce que « Quotidien » s'ouvre
  sur l'accueil : dans un groupe à soi, le lien est caché jusqu'à l'ouverture du groupe.
- Titre de la liste des baux : `leases-page-title`, « Factures récurrentes » (`routes/(app)/leases/+page.svelte`).

### La société, à l'écran et au serveur

- `frontend/src/lib/app/stores/company-identity.svelte.ts` : le cadre lit `GET /api/v1/companies/current` à son montage
  (`load`), pour tout rôle, et n'en garde que le nom, remis à `null` avant chaque lecture et après un échec. Les
  Paramètres le mettent à jour par `set(company.name)` dans `adoptCompany` (`routes/(app)/settings/+page.svelte`), par
  où passe toute société reçue **après** le chargement ; `loadCompany`, la lecture initiale de la page, écrit `data` sans
  toucher au magasin. `clear` au démontage. Un numéro de séquence écarte une réponse périmée.
- Patron d'un réglage de la société : `multi_currency_enabled` (story 37-1) — colonne de `companies`, fonction dédiée
  `companies::update_currency_settings`, route `PUT /api/v1/companies/current/currency-settings` dans `admin_routes`, bloc
  `features/settings/CurrencySettingsSection.svelte`. Patron d'audit plus simple : `update_company_name`
  (`company.updated`, avant et après).
- **Quatre listes de colonnes de `Company` écrites à la main** : `FIND_BY_ID_SQL` et `LIST_SQL`
  (`kesh-db/src/repositories/companies.rs`), `company_select!` (`kesh-api/src/routes/onboarding.rs`), `seed_demo`
  (`kesh-seed/src/lib.rs`). Cinq littéraux de `Company` : `invoice_email.rs`, `invoice_pdf_service.rs`,
  `credit_notes.rs`, `exports/metadata.rs`, `exports/csv_tables.rs`.
- **Miroirs écrits à la main, qu'aucun compilateur ne vérifie** : `CompanyJson` (`kesh-api/src/routes/companies.rs`),
  `CompanyJson` (`frontend/src/lib/features/settings/settings.types.ts`), et le faux magasin de
  `routes/(app)/layout-i18n.test.ts`.
- Remise à zéro : `companies::reset_to_stub_in_tx` énumère les colonnes ; le test
  `reset_restores_the_stub_columns_in_place` (`onboarding_audit_e2e.rs`) rougit pour une colonne oubliée.
- Sauvegarde et import : `ABSENCES_ADMISES_EPIC_37` (`kesh-db/src/backup.rs`) porte déjà des colonnes de `companies`.
  Export : `serialize_company_csv` (`exports/csv_tables.rs`), qui finit
  par `version`, `created_at`, `updated_at`. L'usage du dépôt pose une colonne neuve **en fin de ligne**, après
  `updated_at`, pour qu'un lecteur par position ne se décale pas (`products.csv`, `accounts.csv`,
  `company_invoice_settings.csv`).
- **Une installation, une société** (NA13) : pas de sélecteur. La société affichée ne change que par la remise à zéro,
  l'assistant ou un import, qui démontent le cadre ou ferment la session.
- Migrations : 113 ; la dernière est `20261224000002_leases.sql`, que la 80-4a a récrite sur sa branche et que la 80-4b
  récrira « une seconde et dernière fois ».

## Choix de la fiche

- **C1 — Une migration neuve**, `<horodatage>_company_manages_leases.sql`, et non une troisième récriture de celle des
  baux. *Motifs* : la 80-4a l'a déjà récrite, la 80-4b la récrit encore : une troisième main créerait des conflits et
  ferait recréer toutes les bases persistantes ; la 80-4b en a fait sa dernière récriture ; et un fichier à part se retire
  avec le lot B (D7), sans toucher aux baux. *Coût* : un fichier de plus dans une release qui en porte déjà.
- **C2 — Une colonne de `companies`**, `manages_leases`, et non une table : le cadre lit déjà cette société, pour tout
  rôle ; aucune requête de plus. Les réglages de calcul (comptes d'acompte, prorata) iront à `company_lease_settings`
  (Epic 117).
- **C3 — La case ne garde aucune page ni aucune route.** Elle décide d'un menu, non d'un droit : les écrans, l'API et les
  liens (d'une facture vers son bail) marchent case décochée.
- **C4 — Pas de confirmation en décochant** : rien n'est perdu, et la recocher rend tout. Une phrase sous la case le dit.
- **C5 — Le groupe se place entre « Mensuel » et « Administration »** : le travail avant les réglages. C'est la
  recommandation de la fiche (Q2), appliquée : le Project Lead, à qui elle a été soumise, n'y a pas fait d'objection.
- **C6 — Le chapitre du manuel prend le nom du menu**, « Loyers et baux ». Le fichier `factures-recurrentes.tex` et
  l'étiquette `sec:factures-recurrentes` gardent leur nom : quatre autres stories les citent, le lecteur ne les voit pas.

## Modules touchés (règle de splitting préventif)

- **Lot A — deux** : `frontend/…/leases` (le titre d'une page), `kesh-i18n` ; plus le cadre (`+layout.svelte`), qui
  n'est d'aucun domaine.
- **Lot B — cinq**, la borne : `kesh-db`, `kesh-api`, `kesh-seed` (une liste de colonnes), `kesh-i18n`,
  `frontend/…/settings` ; plus le cadre et `lib/app/stores/`.

Ensemble, six modules : au-delà de la borne. C'est pourquoi les lots se **fusionnent séparément** dans la branche d'epic,
chacun avec sa revue et son gate, sous une seule clé (D8). Toute autre modification de production se déclare avant d'être
faite.

## Critères d'acceptation

Les noms de clés, de routes et de `data-testid` sont des propositions ; un nom changé se change partout.

### Lot A — le menu

1. **AC-1 — Le groupe.** `navGroups` porte un quatrième groupe de clé `loyers`, « Loyers et baux » (`nav-loyers-baux`),
   entre `mensuel` et `administration`, avec une entrée : « Baux » (`nav-leases`) → `/leases`. Il suit l'accordéon : un
   seul groupe ouvert, choix mémorisé, ouvert d'office sur `/leases`. `sidebar-accordion.ts` ne change pas.
2. **AC-2 — L'ancienne entrée** disparaît de « Quotidien », et `nav-recurring-invoices` des quatre catalogues :
   `grep -rn "nav-recurring-invoices" frontend crates` ne rend rien. Cela comprend le commentaire d'historique de
   `i18n-replis-objets.test.ts`, qui se récrit, et son décompte (« 45 objets plats + 3 groupes »,
   déjà périmé d'une unité, → 46 et 4).
3. **AC-3 — Le titre suit le menu** : `leases-page-title` devient « Baux » (titre de page et titre d'onglet), quatre
   locales et replis. Le **titre de section** « Baux », qui le répéterait, est retiré, avec sa clé
   `leases-section-leases` et l'`aria-labelledby` qui le vise ; « Afficher les baux archivés » vient sous l'en-tête de
   page. L'adresse `/leases` ne change pas.
4. **AC-4 — Tout rôle voit le groupe** : la Consultation lit les baux. Les entrées des 80-4c et 80-5c seront montrées à
   tout rôle, elles aussi.
5. **AC-5 — L'ordre des entrées à venir** est écrit en commentaire au-dessus du groupe, comme décision du Project Lead :
   *Baux*, *Loyers du mois*, *Immeubles* (D9). Aucune entrée n'est posée d'avance (D3).

### Lot B — la case

6. **AC-6 — Migration** (C1) : `ALTER TABLE companies ADD COLUMN manages_leases BOOLEAN NOT NULL DEFAULT FALSE`.
   Horodatage fixé à la première tâche du lot, postérieur à toute migration de `main` et des branches ouvertes, celle de
   la 80-5a comprise. Par règle :
   - **P1, P3** : non breaking ; un binaire antérieur lit `companies` par colonnes nommées et n'écrit pas la neuve.
     L'en-tête le dit, avec le SQL de retour (`ALTER TABLE companies DROP COLUMN manages_leases`, puis la ligne de
     `_sqlx_migrations`). **Ce SQL a tourné** : schéma défait égal, par `mariadb-dump --no-data`, à celui d'une base
     arrêtée à la migration précédente ;
   - **P2, P2-bis, P4** : aucun relèvement de `kesh_version_min_required` ; sans objet ;
   - **P5** : une ligne `tracked-by-sqlx` à `docs/migrations-idempotence-audit.md`, total et partition recomptés ;
   - **P6** : `migrations_upgrade_path.rs`, `total` et fenêtre montent ensemble, frontière 34 inchangée ; les autres sites
     du `grep` sont relus un à un ;
   - **P7** : DDL seul, aucune donnée écrite, rien au registre ;
   - **P8** : une fois appliquée hors des bases jetables, elle ne se modifie plus. Empreinte ajoutée à
     `migrations.sha384`, squash régénéré par `scripts/regen-test-schema.sh`.
7. **AC-7 — Lire** : `Company` porte `manages_leases`, les quatre listes de colonnes aussi ; `GET /companies/current` rend
   **`managesLeases`**, toujours présent, à tout rôle et à toute clé d'API en lecture.
8. **AC-8 — Écrire** : `PUT /api/v1/companies/current/leases-settings`, corps `{ "managesLeases", "version" }`, les deux
   exigés ; réponse `200`, la société. Dans `admin_routes` : Comptable et Consultation, `403` ; clé d'API, quelle
   qu'elle soit, `403 API_KEY_ADMIN_FORBIDDEN` ; champ absent ou d'un autre type, `400 VALIDATION_ERROR`, par
   l'extracteur partagé (`impl_validation_extractor!`), et non le `422` d'Axum ; version périmée, `409
   OPTIMISTIC_LOCK_CONFLICT`. **Ordre** : forme, version, puis valeur inchangée : une version périmée est refusée même
   si la valeur est la même. Fonction dédiée du dépôt, qui juge la version sous `FOR UPDATE`, comme
   `update_currency_settings`, et que la route rejoue sur interblocage (`retry_on_deadlock`), comme la sienne ; elle ne
   passe pas par `CompanyUpdate`, que chaque route sœur devrait recopier. **Aucun contrôle des baux existants** : on
   peut décocher avec des baux en cours (D5).
9. **AC-9 — Audit** : action existante `company.updated`, `{ before: { managesLeases }, after: { managesLeases } }`,
   dans la transaction. Une valeur inchangée n'écrit rien, ni version ni audit. Aucun libellé d'action neuf.
10. **AC-10 — Remise à zéro** : `reset_to_stub_in_tx` remet la colonne à `FALSE`. Les données de démonstration laissent la
    case décochée.
11. **AC-11 — Sauvegarde, import, export** : une `Absence::Colonne("companies", "manages_leases")` à
    `ABSENCES_ADMISES_EPIC_37`. Une sauvegarde antérieure s'importe, case décochée ; une sauvegarde qui la porte cochée la
    rend cochée. `company.csv` gagne la colonne `manages_leases` **en dernière position**, après
    `updated_at` : aucune colonne existante ne se décale. Aucun compte de tables ne
    change, ni à la sauvegarde ni à l'export.
12. **AC-12 — La section des Paramètres** : « Loyers et baux » (`settings-leases`), après « Comptabilité », composant
    `LeasesSettingsSection.svelte`. Une case (`settings-leases-enabled`), deux phrases d'aide, un bouton *Enregistrer*
    (`settings-leases-save`), éteint sans modification. `guardUnsavedChanges` retient un départ. Comptable et Consultation
    voient la case **désactivée**, sans bouton, avec le texte existant
    `settings-currency-admin-only`, réemployé (TE10). Un choix non enregistré est **gardé** quand une autre section des
    Paramètres est enregistrée, comme dans `CurrencySettingsSection`.
13. **AC-13 — Conflit et échec** : au `409`, la société est relue et adoptée, la case **garde le choix de
    l'utilisateur** et un avis invite à réessayer ; si la valeur relue est déjà celle qu'il voulait, il n'y a rien à
    enregistrer, et l'avis de succès des autres blocs le dit (« Ces valeurs étaient déjà enregistrées. »,
    `settings-company-conflict-already-saved`, réemployé), sans avis de conflit. Si la relecture échoue, l'avis invite à
    recharger la page. Textes existants `settings-currency-conflict` et `settings-currency-conflict-reload-failed`,
    réemployés. Tout autre refus : le message du serveur, dans la section. **Écart du développement, réponse perdue**
    (délai dépassé, réseau coupé, 502, 504) : la société est relue et adoptée ; si elle porte la valeur voulue, l'écran
    annonce l'enregistrement ; sinon, ou si la relecture échoue, il montre l'erreur et garde le choix.
14. **AC-14 — Effet immédiat.** `companyIdentity` porte aussi `managesLeases` (`false` tant que rien n'est lu, après
    `clear` et après un échec) ; `set` reçoit la société adoptée, et non son seul nom. Enregistrer fait donc paraître ou
    disparaître le groupe **sans recharger la page**. La lecture initiale des Paramètres (`loadCompany`) appelle `set`
    elle aussi : le menu et la case y disent toujours la même chose. Aucune requête de plus au chargement. Un autre
    onglet, ou un autre utilisateur connecté, le voit à son prochain chargement, ou en ouvrant les Paramètres.
15. **AC-15 — Le groupe se montre si `managesLeases` est vrai**, pour tout rôle. Pendant la lecture de la société, il est
    absent, puis paraît. Le filtre s'écrit une fois, sur le groupe (`requires: 'leases'`), non entrée par entrée.
16. **AC-16 — Case décochée, tout le reste marche** (C3) : `/leases`, `/leases/new` et `/leases/<id>`, ouverts par leur
    adresse ou par un lien, s'affichent et s'utilisent comme avant ; aucun `+page.ts` ne lit le réglage. Sur une
    page inscrite au menu de ce groupe (`/leases`, puis celles des 80-4c et 80-5c), tous les groupes sont repliés ; sur
    les autres (nouveau bail, fiche), le menu garde le dernier choix ; un clic en ouvre un. Les routes de l'API des baux
    ne lisent pas le réglage. **Preuve partagée** : le lot B prouve `/leases` et les immeubles ; la fiche d'un bail et
    `/leases/new`, que la 80-4c-bis rétablit, se prouvent là-bas, et la facture d'un bail, restée dans *Factures*, à la 80-5c.
17. **AC-17 — Changement de société** : après une remise à zéro, un import ou une reconnexion, le menu suit la société lue
    au nouveau montage du cadre, jamais la précédente.

### Les deux lots

18. **AC-18 — Textes** : quatre locales, aucune chaîne en dur, aucune clé orpheline (`leases-section-leases` et
    `nav-recurring-invoices` retirées) ; replis égaux au catalogue français.
19. **AC-19 — Manuel** : tâches A4 et B6. Chaque règle visible y figure une fois, aucun ancien nom de menu ne reste.
20. **AC-20 — Accessibilité** : `axe` sans violation sur la page des Paramètres et sur le cadre, groupe ouvert ; la case
    s'atteint et se change au clavier, ses aides lui sont reliées.

## Comportement par rôle

| | Administrateur | Comptable | Consultation |
|---|---|---|---|
| Groupe « Loyers et baux » | si la case est cochée | si la case est cochée | si la case est cochée |
| La case, dans les Paramètres | la change | la lit | la lit |
| Écrans des baux, case décochée | par leur adresse, droits inchangés | de même | de même, en lecture |

## Textes (fr-CH, de-CH, it-CH, en-CH)

| Lot | Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|---|
| A | `nav-loyers-baux` | Loyers et baux | Mietzinse und Mietverträge | Pigioni e contratti di locazione | Rents and leases |
| A | `nav-leases` | Baux | Mietverträge | Contratti di locazione | Leases |
| A | `leases-page-title` (changée) | Baux | Mietverträge | Contratti di locazione | Leases |
| B | `settings-leases-title` | Loyers et baux | Mietzinse und Mietverträge | Pigioni e contratti di locazione | Rents and leases |
| B | `settings-leases-label` | Gérer des loyers et des baux | Mietzinse und Mietverträge verwalten | Gestire pigioni e contratti di locazione | Manage rents and leases |
| B | `settings-leases-help` | Affiche le groupe « Loyers et baux » dans le menu. Décocher la case ne fait que cacher ce groupe : vos baux et vos factures restent. | Zeigt die Gruppe «Mietzinse und Mietverträge» im Menü an. Das Deaktivieren blendet nur diese Gruppe aus: Ihre Mietverträge und Rechnungen bleiben erhalten. | Mostra il gruppo «Pigioni e contratti di locazione» nel menu. Disattivare la casella nasconde solo questo gruppo: i vostri contratti di locazione e le vostre fatture restano. | Shows the “Rents and leases” group in the menu. Clearing the box only hides this group: your leases and invoices remain. |
| B | `settings-leases-help-no-auto` | Kesh ne prépare aucune facture de loyer sans votre demande. | Kesh bereitet ohne Ihre Anforderung keine Mietzinsrechnung vor. | Kesh non prepara alcuna fattura di pigione senza la vostra richiesta. | Kesh prepares no rent invoice unless you ask for it. |
| B | `settings-leases-saved` | Réglage des loyers et des baux enregistré | Einstellung für Mietzinse und Mietverträge gespeichert | Impostazione di pigioni e contratti di locazione salvata | Rents and leases setting saved |

*Enregistrer* vient de `common-save`, la phrase de lecture seule de `settings-currency-admin-only`. **Retirées** :
`nav-recurring-invoices`, `leases-section-leases`. L'allemand suit le catalogue (*Mietzins*, *Mietverträge*) ; l'italien
dit partout *contratti di locazione*, terme du catalogue pour l'objet. Pour les stories suivantes, noms proposés :

| Clé, posée par | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `nav-buildings` (80-4c) | Immeubles | Liegenschaften | Immobili | Buildings |
| `nav-leases-month` (80-5c) | Loyers du mois | Mietzinse des Monats | Pigioni del mese | Rents of the month |

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`, jamais par un libellé traduit.

**Lot A**

- `routes/(app)/layout-menu-loyers.test.ts` (neuf, sur le montage de `layout-i18n.test.ts`) : `le groupe loyers porte Baux, entre
  Mensuel et Administration` ; `Quotidien n'a plus d'entrée vers les baux` ; `Consultation voit le groupe` ; `sur /leases,
  le groupe est ouvert`.
- `sidebar-accordion.test.ts` : `la clé loyers mémorisée est relue` ; `une clé sans ancien défaut vaut fermée`.
- `routes/(app)/leases/`, test de la page : `un seul titre « Baux »`.
- Gardes : `sitesTotal`, recompté (un site de moins) ; `COUPLES_ATTENDUS` 49 → **50** (une entrée ôtée, une posée, un
  groupe), recompté ; `FAMILLES_RESOLUES['nav-']`.
- `sidebar-navigation.spec.ts` : `GROUP_KEYS` à quatre clés, « Quotidien » à onze entrées, groupe `loyers` à une ; les
  relevés de l'oracle de #851 se lisent **par clé de groupe**, non plus par position (`[, , r3, r4]`), libellés d'AC-B5
  bis compris. AC6 (clavier) : le bouton *Loyers et baux* s'intercale entre *Mensuel* et *Administration*. Boucle AC3 :
  un cas de plus, `loyers` sur `/leases`.
- `leases.spec.ts` : une aide `ouvrirLesBaux(page)` (`tests/e2e/helpers/menu.ts`) ouvre le groupe s'il est fermé, puis
  clique ; elle remplace les dix-huit clics. Aucun autre changement au fichier. Si la 80-4b l'a déjà suspendu, l'aide
  s'écrit quand même, et la 80-4c-bis la prouve.

**Lot B**

- `kesh-db`, `tests/company_leases_setting.rs` : `la_case_se_coche_et_se_decoche` ; `valeur_inchangee_n_ecrit_rien` ;
  `version_perimee_refusee`, valeur inchangée comprise ; `une_mise_a_jour_du_nom_garde_la_case`.
- `kesh-api`, `tests/company_leases_setting_e2e.rs` : `administrateur_coche_et_relit` ;
  `consultation_et_cle_de_lecture_lisent_le_reglage` ; `version_perimee_rend_409` ;
  `comptable_et_consultation_recoivent_403` ; `corps_incomplet_refuse` (`400`) ; `audit_avant_et_apres` ;
  `les_routes_des_baux_repondent_case_decochee` ; et la route ajoutée à `admin_pat_denied_e2e.rs`.
- Sauvegarde, import, export : `full_import_of_a_backup_without_the_leases_setting_leaves_it_off`,
  `full_import_round_trip_keeps_the_leases_setting` (`admin_full_import_e2e.rs`) ;
  `serialize_company_csv_porte_le_reglage_des_loyers_en_derniere_colonne` (`csv_tables.rs`).
  `reset_restores_the_stub_columns_in_place` existe : il passe en cochant la case avant la remise à zéro. Le compte des
  colonnes retirées d'`admin_full_import_e2e.rs` (`assert_eq!(retirees, 32, …)`) monte à 33, recompté, et son message
  nomme la colonne.
- Registres : `audit_route_registry.rs` (une route tracée de plus ; 209 → 210 après la 80-4a, recompté),
  `audit_acteur_garde.rs` (trois ajouts, sur le modèle de `update_currency_settings` : l'entrée d'inventaire de la fonction
  neuve du dépôt, `User, 1, AdminSansCle` ; les références à cette fonction, où le libellé du rejeu compte pour une
  occurrence et où le routeur s'ajoute si le handler porte le même nom ; celle du handler au routeur), `textes_coherents.rs` (chemin de la route,
  si le manuel le cite).
- Vitest : `LeasesSettingsSection.test.ts` (`enregistre et rend la société`, `Comptable : case désactivée, sans bouton`,
  `409 : relue, choix gardé`, `409, valeur relue déjà voulue : avis de succès, pas de conflit`, `une autre section
  enregistrée : choix non enregistré gardé`, `valeur changée ailleurs, case non modifiée : elle suit`, `409 et
  relecture en échec`) ; `company-identity.svelte.test.ts` (`load,
  set et clear portent le réglage`, `échec de lecture après une valeur vraie : faux`, `une réponse périmée ne rallume
  pas le menu`) ; `settings-page.test.ts` (`la société adoptée met le menu à jour`, `la lecture initiale met le menu à
  jour`) ; `layout-menu-loyers.test.ts` (`réglage faux : pas de groupe, pour les trois rôles`, `réglage vrai : le groupe`,
  `choix mémorisé sur le groupe caché : tous fermés, un clic en ouvre un`, `réglage faux sur /leases, choix mémorisé
  mensuel : aucun groupe ouvert`).
- E2E, `tests/e2e/leases-menu.spec.ts` : `cocher montre le menu sans recharger, décocher le cache` (un témoin posé sur
  `window` prouve l'absence de rechargement) ; `menu caché : les baux et les immeubles s'ouvrent par leur
  adresse` (`/leases`, `/leases/buildings` et la fiche d'un immeuble, chacune avec son titre et sans renvoi) ; `Comptable et Consultation : case en lecture` ; `axe`. La remise à
  zéro n'a pas d'E2E : le test de la colonne et celui de `clear` la couvrent. La création et la fiche d'un bail, menu caché, attendent la
  80-4c-bis (jusque-là, l'écran ne lit pas `amounts` et `leases.spec.ts` est suspendue) ; sa facture attend la 80-5c.
- Specs qui passent par le menu (`leases.spec.ts`, `sidebar-navigation.spec.ts`, `buildings.spec.ts`,
  `company-name-header.spec.ts`, dont l'AC5 clique `nav-group-loyers-toggle`, et `leases-month.spec.ts` s'il existe) : une
  aide `reglerLoyersEtBaux(ctx, true)` coche la case au montage, **après** `seedTestState`, qui la remet à zéro. Quand le
  seed est dans un `beforeAll`, sans page, le montage ouvre une page depuis `browser` et s'y connecte en administrateur
  avant d'appeler l'aide : `authedApiContext(page)` lève sans connexion préalable. Le second arrivé l'ajoute.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 (A) | l'entrée des baux reste aussi dans « Quotidien » | `layout-menu-loyers.test.ts` ; `COUPLES_ATTENDUS` |
| M2 (A) | *Baux* passe sous `comptableOnly` | `Consultation voit le groupe` |
| M3 (B) | la condition du groupe est retirée | `réglage faux : pas de groupe` |
| M4 (B) | `set` ne prend plus que le nom | `company-identity.svelte.test.ts` ; E2E `sans recharger` |
| M5 (B) | la route passe dans `comptable_routes` | `comptable_et_consultation_recoivent_403` |
| M6 (B) | la colonne est retirée de `reset_to_stub_in_tx` | `reset_restores_the_stub_columns_in_place` |
| M7 (B) | la colonne du CSV passe avant `version` | `serialize_company_csv_porte_le_reglage_des_loyers_en_derniere_colonne` |
| M8 (B) | la garde « valeur inchangée » est retirée | `valeur_inchangee_n_ecrit_rien` |
| M9 (B) | un `+page.ts` renvoie `/leases`, puis `/leases/buildings`, à l'accueil case décochée | E2E `menu caché`, à chacune |
| M10 (B) | `DEFAULT` retiré de la colonne, dans la migration **et** dans le squash `test-schema` régénéré (sinon seul `test_schema_guard` rougit) ; les deux se restaurent | import d'une sauvegarde antérieure ; garde des absences |
| M11 (B) | `load` ne remet plus le réglage à `false`, ni avant la lecture ni après l'échec | `échec de lecture après une valeur vraie : faux` |
| M12 (B) | `loadCompany` n'appelle plus `set` | `la lecture initiale met le menu à jour` |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair, jointes au Dev
Agent Record et au prompt de la revue.

- **Lot A** : le menu, quatre groupes fermés, puis « Loyers et baux » ouvert ; « Quotidien » ouvert, sans l'ancienne
  entrée ; la liste des baux sous son titre neuf ; le menu dans les **quatre langues** (le titre du groupe peut tenir sur
  deux lignes ; il ne se coupe pas).
- **Lot B** : la section décochée ; cochée, avec le menu paru ; modifiée, *Enregistrer* actif ; en conflit ; vue par un
  Comptable ; la liste des baux et celle des immeubles ouvertes par leur adresse, menu caché.

La capture du manuel `baux-liste.png` se refait à la 80-4c-bis, qui change toute la liste ; le lot A la refait seulement
si la release part avant elle.

## Tâches

### Lot A — le menu (livrable seul)

- [x] **A0 — Départ** : relire `navGroups` à la tête de l'epic ; `grep -rn "nav-recurring-invoices\|Factures récurrentes"`
  sur `frontend`, `crates`, `docs`, `website`.
- [x] **A1 — Tests rouges** ; commit.
- [x] **A2 — Menu, titre, catalogues, gardes** (AC-1 à AC-5, AC-18) ; commit.
- [x] **A3 — E2E** : `helpers/menu.ts`, `leases.spec.ts`, `sidebar-navigation.spec.ts` ; mutations M1 et M2 ; commit.
- [x] **A4 — Manuel** (`.tex` seulement ; marqueurs `% R…` à la suite du plus grand, recompté). **Noms à corriger, tous
  relevés au `grep`** : `factures-recurrentes.tex` (titre du chapitre, deux étapes « *Quotidien* → *Factures
  récurrentes* », légende de `baux-liste.png`) ; `bienvenue-dans-kesh.tex` (liste des chapitres réécrits) ;
  `premiers-pas.tex`, § « L'écran de Kesh » (« trois groupes » → quatre, nommés). Une phrase neuve en tête du chapitre :
  où se trouve ce qui touche aux loyers et aux baux. Le renvoi de `facturation.tex` porte sur l'étiquette, il ne change
  pas. Rien dans le manuel d'administration ni au guide de l'API. Sur le site, « factures récurrentes » désigne une
  fonction à venir (les abonnements) : `website/roadmap.html` et sa jumelle ne changent pas ici. Le groupe et le nom
  neufs se disent à l'annexe des versions, à la release.
- [x] **A5 — Recette, gates** : contrôles du frontend, `textes_coherents`, gate complet, E2E complet au dernier commit de
  code ; push de la branche ; fusion dans l'epic.
- [ ] **A5, condition de release** : si la 80-4c-bis n'est pas dans la release qui livre le lot A, refaire
  `docs/manual/fr/screenshots/baux-liste.png` avant de régénérer les PDF : elle montre encore l'ancien menu et l'ancien
  titre, sous une légende neuve.

**Le lot A fusionné, la release peut partir.** Rien, à l'écran ni au manuel, n'y parle d'une case.

### Lot B — la case

- [x] **B0 — Départ** : les 80-4a, 80-4b et 80-4c fusionnées ; horodatage choisi après relevé des migrations de `main` et des
  branches ouvertes ; base `kesh_80_6` jetable ; SQL de retour joué, schémas comparés.
- [x] **B1 — Tests rouges** ; commit.
- [x] **B2 — Migration et ses suites** (AC-6) ; commit.
- [x] **B3 — Dépôt, route, audit, remise à zéro, sauvegarde, export** (AC-7 à AC-11) ; commit.
- [x] **B4 — Section des Paramètres, magasin, menu** (AC-12 à AC-17, AC-20) ; commit.
- [x] **B5 — E2E** et mutations M3 à M12 ; commit. Si la 80-4c-bis ou la 80-5c est déjà fusionnée, le lot B ajoute à
  `leases-menu.spec.ts` le test qui lui revenait.
- [x] **B6 — Manuel et guide de l'API** ; commit. **Chaque règle, une fois** :
  - *Manuel de l'utilisateur*, première sous-section du chapitre « Loyers et baux », « Afficher le menu » : où est la
    case ; **décochée au départ**, donc aussi après la mise à jour ; l'administrateur seul la change, les autres rôles
    la lisent ; l'effet est immédiat dans l'onglet, au prochain chargement ailleurs ; elle vaut pour toute la société,
    non pour un utilisateur ; la décocher ne fait que cacher le menu : rien n'est effacé, les factures restent dans
    *Factures*, le rapprochement les propose toujours, un bail s'ouvre encore par son adresse ; Kesh ne prépare aucune
    facture sans votre demande ; la réinitialisation la décoche ; **si le menu manque alors que la case est cochée,
    rechargez la page**.
  - `premiers-pas.tex` : le quatrième groupe ne paraît que si la société gère des loyers, avec renvoi au
    chapitre ; et, à la règle des pages hors du menu, quand le groupe est
    caché, une page de ce groupe, ou un dernier choix qui portait sur lui, laisse tous les groupes repliés ; un clic en
    ouvre un.
  - `exports-de-souverainete.tex` : `company.csv` porte en dernière colonne `manages_leases` (`true` ou `false`), la case
    *Gérer des loyers et des baux*. Pas de phrase d'historique ici.
  - *Administration* : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.31.0 » (nombre de migrations, celle-ci en une phrase,
    **« cochez la case pour voir le menu »**, le champ, la route et la
    colonne de `company.csv`, en fin de ligne, pour les intégrations) ;
    `sauvegarde-et-restauration.tex`, § « Compatibilité » (une sauvegarde antérieure revient case décochée) ;
    `securite.tex` (compte des routes tracées, recompté).
  - `docs/api-external.md` : `managesLeases` de `GET /companies/current` et la route neuve ; le réglage n'agit que sur le
    menu de l'écran, non sur l'API ; `company.csv` de l'export global gagne `manages_leases` en dernière colonne.
- [x] **B7 — Recette, gates** (recette et contrôles ciblés faits ; gate complet, E2E complet et fusion restent) : base remise à zéro, gate complet, contrôles du frontend, E2E complet au dernier commit de
  code ; push de la branche ; fusion dans l'epic.

### Si le lot B sort de la release

Le Project Lead le décide. **Si le lot B ne part pas dans la release qui livre les baux, il devient la story 80-6b d'un
epic ultérieur, et la 80-6 se clôt sur le lot A.** Sa migration sort avec lui. La fiche de la 80-6b se rouvre alors par
une boucle neuve, avant tout code : AC-6 (P7), AC-11, M10, B6 et les notes de version s'y récrivent, car « décochée au
départ » ferait disparaître le menu de qui s'en sert déjà. Elle y traite les sociétés qui ont un bail ou un immeuble, à
la montée de version **et** à l'import d'une sauvegarde faite entre les deux releases (reprise de classe B à
`POST_RESTORE_BACKFILLS`, avec son test). Rien de cela ne se code ici : tant que le lot part avec les baux, aucune
installation réelle n'a de bail.

## Dev Notes

- **Ordre dans l'epic.** Le lot A part **tout de suite**, en parallèle de la fin de la 80-4a, avant que la 80-4b ne
  suspende `leases.spec.ts`, et **avant la 80-4c** : il lève sa question Q1. Le lot B part dès la fusion de la 80-4c,
  sans attendre la 80-4c-bis, et de préférence avant l'E2E de celle-ci ; il peut avancer en parallèle des 80-5a et 80-5a-bis. Aucun des deux n'est sur le chemin critique.
- **Recoupements du lot B** : la 80-5a porte aussi une migration ; la première des deux fusionnée trouve 114, la seconde
  115, sauf migration entrée d'ici là par la 0.30.0 : le nombre se recompte à la fusion. Sites :
  `migrations_upgrade_path.rs`, table d'audit, manuel, squash. À l'intégration, Epic 70 et Epics 86 et 87 : `sitesTotal`,
  registre des routes, migrations. L'epic du menu déplacera le groupe.
- **Charte.** NA1 : écart assumé, par décision ; ce groupe n'est pas un des domaines de la charte, et *Baux* y précède
  les opérations du mois. NA2 : « Quotidien » descend à onze entrées, encore au-delà de sept ; l'epic du menu le règle.
  NA5 : c'est ce que fait le réglage. NA9 : les adresses restent `/leases…`. Écart laissé : la section emploie une case
  brute, comme `CurrencySettingsSection` et `SessionIdleSection` ; aucun composant de case n'existe.
- **Angles morts assumés**
  1. Si la lecture de la société échoue au chargement, le groupe reste caché jusqu'au rechargement suivant, comme le nom
     de la comptabilité (D10), ou jusqu'à l'ouverture des Paramètres, qui relisent la société. Les écrans restent
     ouverts par leur adresse.
  2. Un instant après chaque chargement complet, le groupe n'est pas encore là, puis « Administration » descend d'un cran.
  3. Case décochée, un choix mémorisé sur ce groupe laisse tous les groupes fermés hors des pages du menu ; un clic en
     ouvre un. La mémoire n'est pas effacée : recochée, la case rend le groupe ouvert.
  4. Une fiche de bail n'ouvre pas le groupe d'office : défaut général du menu (#1785, #1881).
  5. Le rejeu sur interblocage (AC-8) n'a ni test ni mutation : la case ne verrouille que la société, sans le cycle avec
     les exercices que teste la route sœur.
  6. Un choix non enregistré, devenu égal à une société adoptée d'ailleurs, reste en mémoire : si une adoption suivante
     change de nouveau la valeur, la case reprend ce choix et *Enregistrer* se rallume. Rien ne s'écrit sans clic.
- **Hors périmètre** : les entrées *Immeubles* et *Loyers du mois* (80-4c, 80-5c), acomptes et décompte ; un choix par
  utilisateur ; toute garde des écrans ou de l'API ; une case dans l'assistant de départ ; un réglage du même genre pour
  d'autres fonctions ; le menu par domaine et sa table des droits (NA1, NA4).

### Ce qui change dans les autres fiches

| Fiche | Changement | État au 2026-12-26 |
|---|---|---|
| 80-4b | `leases.spec.ts` : aide `ouvrirLesBaux`, le second arrivé reprend ; chapitre nommé « Loyers et baux » | porté |
| 80-4c | entrée `nav-buildings` → `/leases/buildings`, à la troisième place, au lieu du bouton ; dépend du lot A ; `COUPLES_ATTENDUS` + 1 | porté |
| 80-4c-bis | état des lieux du menu ; `leases.spec.ts` repris par l'aide de menu ; chapitre ; `leases-section-leases`, déjà retirée par le lot A, à ôter de son AC-7 et de sa liste des clés retirées ; E2E : la création et la fiche d'un bail, menu caché (2026-12-27) | porté |
| 80-5a | horodatage et total des migrations selon l'ordre de fusion | porté |
| 80-5c (alors 80-5b) | entrée `nav-leases-month` → `/leases/invoices`, entre *Baux* et *Immeubles*, montrée à tout rôle ; titre de page « Loyers du mois », égal à l'entrée, dans les quatre langues ; bouton `leases-month-link` et sa clé retirés, lien de retour inutile ; dépend du lot A ; `COUPLES_ATTENDUS` + 1, `sidebar-navigation.spec.ts`, aide de menu dans `leases-month.spec.ts` ; manuel : l'écran s'ouvre par le menu ; E2E : la facture d'un bail dans *Factures*, menu caché (2026-12-27) | porté |

## Questions au Project Lead

Aucune ouverte.

- **Q1 — Une story en deux lots, ou deux stories ?** **Tranchée** le 2026-12-26 : une seule, en deux lots (D8).
- **Q2 — Où placer le groupe ?** **Recommandation appliquée**, sans objection du Project Lead : entre « Mensuel » et
  « Administration » (C5).
- **Q3 — Ordre des entrées ?** **Tranchée** le 2026-12-26 : *Baux*, *Loyers du mois*, *Immeubles* (D9).

## Notes de version

- **Lot A — Menu « Loyers et baux »** : tout ce qui touche aux loyers et aux baux se trouve au même endroit du menu.
- **Lot B — Réglage « Gérer des loyers et des baux »** : décoché au départ. Pour voir le menu, un administrateur coche la
  case dans *Administration* → *Paramètres*. La décocher cache le menu sans rien effacer.
- **Lot B — Guide de l'API** : `managesLeases` dans `GET /companies/current`, route
  `PUT /companies/current/leases-settings` ; `company.csv` de l'export global gagne `manages_leases` en dernière colonne,
  sans déplacer les autres (ajouts, sans rupture).
- **Lot B — Migration** (non breaking) : une colonne de plus sur la société. Sauvegarde complète d'avant la mise à jour
  obligatoire, en tête des notes.

## Change Log

- 2026-12-26 — Fiche rédigée, sur `124fbcbbb`. Deux lots, 20 critères, 14 tâches (A0 à A5, B0 à B7), 11 mutations,
  3 questions. Validation à lancer.
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 12 LOW.
  M1 : repli du lot B écrit en règle (story 80-6b, fiche rouverte), sans code d'avance. M2 : changements des autres fiches
  écrits ici. M3 : colonne de `company.csv` en dernière position, selon l'usage du dépôt, et dite au manuel, au guide et
  aux notes. LOW : onze corrigés ; un écarté, prémisse fausse (LOW 7 : `facturation.tex:882` porte bien
  `\S\ref{sec:factures-recurrentes}`). Décisions du Project Lead portées : D8 à D11, titre de section retiré,
  *Mietzinse*, release 0.31.0. Après la passe : 20 critères, 14 tâches, 11 mutations, aucune question ouverte. Passe
  suivante à lancer.
- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 9 LOW. Huit
  corrigés ici, prémisses relues au code : L1 à L5, L7 à L9. L6 (fichier d'epic et registre) se porte par l'agent qui
  tient ces fichiers. L2 : texte existant réemployé ; « aucun avis » n'était pas une décision du Project Lead. Après la
  passe : 20 critères, 14 tâches, 12 mutations (M12 neuve), aucune question ouverte. **Le lot A est prêt pour le
  développement dès ce commit.** Le lot B attend une courte passe ciblée sur ce lot de corrections, et la fusion de la
  80-4b.
- 2026-12-26 — **Validation, passe 3** (ciblée sur la remédiation de la passe 2, contexte frais, Sonnet) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW, tous du lot B, corrigés ici et contrôlés au `grep`, sans passe de plus : AC-16 et règle du manuel
  étendues à toute page du groupe ; deux tests Vitest ajoutés ; rejeu de l'AC-8 en angle mort assumé. Ligne 80-5b du
  tableau passée à « porté ».
- 2026-12-26 — **Validation terminée**, en trois passes : Fable 5.2, Opus 5.6, Sonnet (ciblée). Tendance (CRITICAL / HIGH /
  MEDIUM / LOW) : 0/0/3/12, 0/0/0/9, 0/0/0/4 ; de la première à la troisième passe, 3 MEDIUM et 25 LOW, dont un écarté
  (prémisse fausse). 20 critères, 14 tâches, 12 mutations, aucune question ouverte. **Lot A** : en développement. **Lot B** :
  prêt pour le développement après la fusion de la 80-4b.
- 2026-12-26 — **Lot A développé** (Opus 5.6) : tâches A0 à A4 faites, A5 en partie (recette et contrôles ciblés ; gate
  complet, E2E complet et fusion restent). Revue de code à lancer. Lot B à développer.
- 2026-12-26 — **Lot A, revue de code, passe 1** (complète, contexte frais, Fable 5.2, `713eb5235..8406b3158`) :
  0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW ; prémisses relues au code, toutes justes. **Remédiation en un lot** : L1, condition
  de release écrite dans A5 (capture `baux-liste.png`) ; L2, `loyers` ajouté à `company-name-header.spec.ts` ; L3, garde
  tautologique retirée, oracle de #851 prouvé par mutation ; L6, `<div>` inutile retiré, commentaire « 3 groupes »
  corrigé. Laissés : L4 (aucune attente d'une ligne ne prouve qu'une navigation interne est finie ; les dix-huit appels
  partent d'une page stable, et l'échec serait bruyant) ; L5, angle mort déclaré, du ressort de #1785 et #1881 ; les
  simulations recopiées de `layout-menu-loyers.test.ts` (L6), les `vi.mock` se partageant mal.
- 2026-12-26 — **Lot A, revue de code, passe 2** (ciblée, contexte frais, Sonnet 5.6, `e265b530f`) : 0/0/0/1, un fichier
  oublié à la liste des fichiers, ajouté. **Revue du lot A terminée** en deux passes, tendance 0/0/0/6 → 0/0/0/1. Restent
  le gate complet et l'E2E complet.
- 2026-12-26 — **Lot A : gates complets verts**, sur `edca19d06`, serveur d'exécution. gate-ci : 10077 passés, 0 échec,
  43 ignorés. E2E complet : 903 passés, 28 ignorés, 8 échecs attendus (sept de la KF-029 ; KF-077,
  `supplier-invoice-vat-codes.spec.ts:323`, même message). **Lot A terminé** ; la story reste `in-progress` pour le lot B.
- 2026-12-27 — **Lot B, validation, passe 3 bis** (Sonnet, contexte frais ; rapport hors dépôt, `kesh-gate-logs/e80/`),
  remédiée par Opus 5.6, texte seul. Findings : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW. **M1**, fiche périmée sur la branche
  d'epic : levé par la fusion de `story/80-4-fiches`. **M2**, E2E, M9 et capture intenables avant la 80-4c-bis et la 80-5a ;
  tranché par l'orchestrateur : le lot B part dès la fusion de la 80-4c, son E2E, M9 et sa recette se bornent à `/leases` et
  aux immeubles ; la fiche d'un bail, menu caché, passe à la 80-4c-bis, sa facture à la 80-5c, une ligne dans chacune.
  **LOW** : `company-name-header.spec.ts` à la liste des specs qui cochent la case (L1) ; les trois ajouts
  d'`audit_acteur_garde.rs` (L2) ; M10 porte aussi sur le squash (L3). Compte inchangé : 20 critères, 14 tâches,
  12 mutations, aucune question ouverte.
- 2026-12-27 — **Lot B, validation, passe 4, ciblée** sur `95b28636d` (Opus 5.6, contexte frais ; rapport hors dépôt,
  `kesh-gate-logs/e80/`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, de texte, corrigés et contrôlés au `grep`, sans passe de
  plus : test reporté ajouté par le lot B s'il arrive second (L1, B5) ; `/leases/new`, menu caché, au test de la 80-4c-bis
  (L2) ; connexion en administrateur avant `reglerLoyersEtBaux` (L3). **Validation du lot B terminée.** Tendance
  (CRITICAL / HIGH / MEDIUM / LOW) : 0/0/3/12 (Fable 5.2), 0/0/0/9 (Opus 5.6), 0/0/0/4 (Sonnet, ciblée), pour les deux
  lots ; puis, pour le lot B, 0/0/2/3 (Sonnet), 0/0/0/3 (Opus 5.6, ciblée). 20 critères, 14 tâches, 12 mutations, aucune
  question ouverte.
- 2026-12-27 — **Lot B développé** (Opus 5.6) : tâches B0 à B6 faites, B7 en partie. Revue de code à lancer, puis gate complet
  et E2E complet.
- 2026-12-27 — **Lot B, revue de code, passe 1** (complète, Sonnet 5.6, contexte frais ; rapport hors dépôt,
  `kesh-gate-logs/e80/`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW. Remédiés par Opus 5.6, sans code de production : manuel,
  R2116, R2118 et R2119 précisées, R2121 neuve (L1 à L3) ; guide de l'API (L4) ; angle mort n° 6 (L5) ; AC-13, captures et
  nom de branche de cette fiche (L6). Hors diff : le manuel d'administration ne dit plus que la 0.31.0 suit la 0.29.0.
  Tests qui lisent le manuel rejoués. **Revue du lot B terminée** en une passe. Gate complet en file, E2E complet compris,
  commun aux 80-4c, 80-4c-bis et 80-6 (lot B), sur la tête de cette branche.
- 2026-12-27 — **Réunion avec les 80-5a et 80-5a-bis** (`story/80-lot-loyers`, tête `22d4e743e` fusionnée par Opus 5.6), pour un
  seul gate de l'epic, qui remplace celui prévu à l'entrée précédente. Douze fichiers en conflit. Recomptés à la source :
  115 migrations (14 + 101 + 0 à l'audit), fenêtre `total - 81` à frontière 34 ; 212 routes, 204 tracées, 217 au registre,
  175 sans écriture au journal, dont 56 rejouées ; 38 colonnes retirées de la sauvegarde 0.17.6. Squash régénéré. Manuel :
  « Préparer » et « Voir et valider les loyers » après « Modifier » ; R2133 va à la facturation du loyer ; les règles de la
  périodicité et des immeubles, réécrites par les 80-4c et 80-4c-bis, ne sont gardées que dans cette version.
- 2026-12-27 — **Réunion avec les 116-5 et 116-6** (même branche, tête `36575ecda`), pour le même gate. Trois fichiers en
  conflit. `sitesTotal` 6115 ; 277 fonctions de libellé, 251 conformes. Règles de la 116-5 renumérotées. Un test de la QR
  d'un loyer vérifie que le rapprochement retrouve le numéro devant la période. R2141 dit qu'un loyer payé plus d'un jour
  avant la date de sa facture ne se rapproche pas encore : c'est l'objet de la 116-1.
- 2026-12-27 — **Revue indépendante des deux réunions** (Opus, rapport hors dépôt, `kesh-gate-logs/e80/`) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 2 LOW, prémisses relues au code, puis remédiés par Opus 5.6. La section du guide de l'API que lit
  `lease-helpers.test.ts` s'arrête avant « Préparer les factures de loyer » (22 codes) ; 81 dans deux commentaires de
  `migrations_upgrade_path.rs` ; le refus `LEASE_PERIODICITY_NOT_AT_BOUNDARY` nomme le champ comme l'écran, dans les quatre
  langues et le repli. Un rouge de plus, trouvé par la suite Vitest entière et non par la revue : `provider-labels.test.ts`
  suit `DATABASE_ERROR` dans `database_error_de_lot`, où la 80-5a l'a déplacé.
- 2026-12-27 — **clôture** : gate complet et E2E complet verts, communs à la réunion des loyers : `gate-ci.sh` 10 364 passés, 0 échec, 43 ignorés sur `c9837f7df` ; E2E 926 passés, 28 ignorés, 7 échecs, tous de la KF-029, sur `7e04451b4` (la fiche de la 80-5b seule les sépare).

## Dev Agent Record

### Agent Model Used

Lot A : Opus 5.6 (2026-12-26). Lot B : Opus 5.6 (2026-12-27).

### Debug Log References

Lot A : `kesh-gate-logs/s80-6a/` (`rouge.log`, `vert.log`, `m1.log`, `m2.log`, `check.log`, `lint.log`, `unit.log`,
`build.log`, `textes.log`, `i18n.log`, `e2e.log`), captures et mesures sous `captures/` et `captures-<locale>.log`.

### Completion Notes List

**Lot A — étape 0 (A0), prémisses relues à `713eb5235`** : aucune n'a bougé. `navGroups` à trois groupes, « Quotidien » à
douze entrées ; `COUPLES_ATTENDUS = 49` ; `sitesTotal: 5950` ; dix-huit clics sur `nav-link-leases` dans
`leases.spec.ts` ; relevés de #851 lus par position (`const [, , r3, r4]`) ; « trois groupes » dans `premiers-pas.tex`.
Le `grep` de « Factures récurrentes » ne rend, hors des sites de la fiche, que `kesh-api/src/mail/mod.rs:59` (un
commentaire qui nomme la fonction de l'issue #223, non le menu) et la feuille de route du site : inchangés.

**Lot A — ce qui est fait**
- AC-1, AC-2, AC-4, AC-5 : groupe `loyers` entre `mensuel` et `administration`, une entrée, « Baux », pour tout rôle ;
  l'ancienne entrée et `nav-recurring-invoices` retirées partout. `sidebar-accordion.ts` inchangé.
- AC-3 : titre de page et d'onglet « Baux » ; titre de section, sa clé et l'`aria-labelledby` retirés. La `<section>`,
  qui n'avait plus de nom, est retirée sans remplaçant (revue P1, L6).
- AC-18 : quatre catalogues ; `sitesTotal` 5950 → **5949**, `COUPLES_ATTENDUS` 49 → **50**, relevés par les gardes.
- Oracle de #851 : relevés rendus par clé ; l'oracle exige en plus que les
  dix-huit entrées soient atteignables au départ. Il ne peut plus passer à vide.
- Manuel : chapitre, deux chemins de menu, légende, liste des chapitres réécrits, « quatre groupes ». Phrase de tête
  marquée **R2017** : le plus grand marqueur était R2016, dans l'arbre de la 80-4b, développée en parallèle ; à recompter
  à la fusion.

**Lot A — ce qui a tourné** (station, `mem-guard`) : tests rouges d'abord (11 rouges sur 61, `f5ec1a080`), puis verts
(61 sur 61) ; les deux tests neufs de `sidebar-accordion.test.ts` étaient verts d'emblée, ce module ne changeant pas.
`npm run check` 0 erreur ; `lint-i18n-ownership` vert ; Vitest complet 618 fichiers, 11129 tests verts ; `npm run build`
vert ; `textes_coherents` 81 sur 81 ; `kesh-i18n` 45 sur 45 ; E2E `sidebar-navigation.spec.ts` et `leases.spec.ts`,
44 sur 44, sur la base `kesh_80_6a`. Les contrôles du frontend et ces deux specs ont été rejoués après la dernière
retouche de code (le chevron), mêmes résultats (`check2.log`, `unit2.log`, `build2.log`, `e2e2.log`) ; les contrôles Rust
la précèdent, aucun fichier qu'ils lisent n'ayant changé depuis. **Ni gate complet ni E2E complet** : à l'orchestrateur (A5).

**Lot A — mutations** : M1 (entrée laissée aussi dans « Quotidien ») : 3 rouges, dont `Quotidien n'a plus d'entrée vers
les baux` et `COUPLES_ATTENDUS` (51 au lieu de 50). M2 (*Baux* sous `comptableOnly`) : 1 rouge, `Consultation voit le
groupe`. Fichier restauré, comparé et touché après chacune.

**Lot A — remédiation de la revue P1, ce qui a tourné** : `npm run check` 0 erreur ; `lint-i18n-ownership` vert ; Vitest
ciblé (menu, liste des baux, accordéon, gardes i18n, sélecteurs E2E), 16 fichiers, 224 tests verts ; `npm run build`
vert ; E2E `sidebar-navigation`, `leases` et `company-name-header`, 51 sur 51 ; manuel de l'utilisateur compilé hors du
dépôt (`make user`, trois passes, stable), textes neufs relus dans le PDF. Deux mutations de l'oracle de #851 :
`overflow-y-auto` retiré, quatre tests rouges (AC-B5 et AC-B5 bis, deux variantes), mais par le délai de 180 s : le
scénario ne peut plus cliquer *Serveur MCP*, hors de la fenêtre, et n'arrive pas à l'assertion. Une seconde mutation,
`overflow-hidden` sur la seule page `/admin/mcp`, fait donc rougir l'assertion même : AC-B5, deux variantes sur deux,
« entrées d'Administration perdues sur /admin/mcp », sept entrées nommées. Fichier restauré, comparé et touché, frontend
reconstruit.

**Lot A — recette visuelle** : dix-sept captures, thème clair, données inventées, sous `kesh-gate-logs/s80-6a/captures/`
(page `avant-apres.html`) : quatre groupes fermés, « Quotidien » ouvert, « Loyers et baux » ouvert et liste des baux dans
les quatre langues, et la liste en Consultation. Le titre du groupe tient sur une ligne en français et en anglais, sur
deux en allemand et en italien, sans coupure. Les premières captures montraient le chevron rétréci dès que le titre
passait sur deux lignes : il garde maintenant ses 16 px (`shrink-0`), mesurés dans les quatre langues. Pas de capture
« avant ». Observé hors périmètre, non corrigé : juste après la connexion, l'écran reste en français jusqu'au prochain
chargement complet de la page, quelle que soit la langue de l'installation (`routes/+layout.svelte` ne lit les textes
qu'à son montage, session ouverte).

**Lot B — étape 0 (B0)**, prémisses relues à `9b093884c` (tête de la 80-4c-bis, fiches de l'epic fusionnées) : la plus grande
migration de toutes les branches et de tous les worktrees est `20261226000001` ; la neuve prend `20261227000001`. Bases jetables
`kesh_80_6b*`. **SQL de retour joué** : base montée à la tête, colonne et ligne de `_sqlx_migrations` retirées ; son
`mariadb-dump --no-data` est identique à celui d'une base arrêtée à `20261224000002` ; la migration s'y rejoue ensuite.

**Lot B — ce qui est fait** :
- AC-6 : migration, squash, empreinte, audit P5 (114 lignes, 14 + 100 + 0), fenêtre `total - 80` à frontière 34 (P6 ; les
  autres sites se résolvent par version), P7 sans objet.
- AC-7 à AC-11 : `Company.manages_leases`, `companies::update_leases_settings`, route sous Administrateur (83 couples),
  audit `company.updated`, remise à zéro, absence admise à l'import, dernière colonne de `company.csv`. Registres : 210
  routes, 202 tracées, 215 au total, 55 rejouées sans écriture au journal.
- AC-12 à AC-17 : `LeasesSettingsSection.svelte` ; `companyIdentity.set(company)` et `managesLeases` ; groupe `requires:
  'leases'`, filtré au seul rendu, si bien que la recherche du groupe d'un chemin garde les quatre.
- E2E : `afficherLoyersEtBaux(browser)` dans les quatre specs qui passent par ce groupe ; `leases-menu.spec.ts`, avec le test
  de la création et de la fiche d'un bail, menu caché, que la 80-4c-bis lui laissait (B5).
- Manuel : R2111 à R2121, sans collision dans les autres worktrees.

**Lot B — écarts et compléments, à regarder en revue** :
1. **Réponse perdue** : écart porté à l'AC-13.
2. Le choix non enregistré vit à part de la société (`choice`), au lieu de la recopie par effet de
   `CurrencySettingsSection` : une autre section enregistrée ne l'efface pas, sans effet à écrire.
3. `UPDATE` sans `AND version = ?` : la ligne est tenue `FOR UPDATE` depuis la lecture qui a jugé la version.

**Lot B — tests rouges** : frontend, code de production d'avant et tests neufs : 14 rouges sur 187, et le fichier de la section
qui ne se charge pas (composant absent). Rust : rouge par compilation, la colonne et le dépôt n'existant pas encore.

**Lot B — mutations** M3 à M12, toutes rouges sur le test que le tableau nomme. Une première M9 était un faux rouge (serveur non
démarré, binaire de M10) ; rejouée avec un binaire reconstruit. M4 n'a été jouée que sous Vitest.

**Lot B — contrôles joués** (ciblés, base `kesh_80_6b`) : `check`, `lint-i18n-ownership`, build ; Vitest 2794 verts (149 fichiers) ;
clippy de l'espace de travail, puis de `kesh-db` et `kesh-api` après les corrections de test ; `kesh-db` 206 verts (dont toutes les
montées et reprises qui passent par `tests/common`) ; `kesh-api` 539 joués, trois rouges corrigés (deux décomptes, une
phrase du manuel que G18 refuse) puis rejoués verts ; `kesh-seed` et `kesh-i18n` 47 verts ; Playwright, 70 tests de cinq
specs, 69 verts et un interrompu par `ERR_NETWORK_CHANGED` (cas de `docs/testing.md`), rejoué vert. Manuels compilés dans un
dossier jetable. **Non joués** : gate complet et E2E complet, à l'orchestrateur.

**Lot B — recette visuelle** : `kesh-gate-logs/s80-6b/avant-apres.html`, huit captures, toutes ouvertes, sans défaut visible
(les captures 02 et 08 ne l'ont été par le développeur qu'après la revue). Sans capture : « déjà enregistré », relecture en
échec, rôle Consultation.

### File List

Lot B
- `crates/kesh-db/` : `migrations/20261227000001_company_manages_leases.sql` (neuf), `migrations.sha384`,
  `test-schema/0001_schema_squash.sql`, `src/entities/company.rs`, `src/repositories/companies.rs`, `src/backup.rs`,
  `tests/company_leases_setting.rs` (neuf), `tests/migrations_upgrade_path.rs`, `tests/common/mod.rs`
- `crates/kesh-api/src/` : `lib.rs`, `routes/companies.rs`, `routes/onboarding.rs`, `routes/credit_notes.rs`,
  `routes/invoice_email.rs`, `routes/invoice_pdf_service.rs`, `exports/csv_tables.rs`, `exports/metadata.rs`
- `crates/kesh-api/tests/` : `company_leases_setting_e2e.rs` (neuf), `admin_full_import_e2e.rs`, `admin_pat_denied_e2e.rs`,
  `audit_acteur_garde.rs`, `audit_route_registry.rs`, `onboarding_audit_e2e.rs`
- `crates/kesh-seed/src/lib.rs`, `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/` : `lib/features/settings/LeasesSettingsSection.svelte` (neuf) et son test (neuf), `settings.api.ts`,
  `settings.types.ts`, `CurrencySettingsSection.test.ts`, `lib/app/stores/company-identity.svelte.ts` et son test,
  `routes/(app)/+layout.svelte`, `layout-menu-loyers.test.ts`, `layout-i18n.test.ts`, `routes/(app)/settings/+page.svelte` et son
  test, `routes/(app)/accounts/accounts-currency.test.ts`, `routes/onboarding/onboarding-end.test.ts`,
  `lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/` : `leases-menu.spec.ts` (neuf), `helpers/menu.ts`, `leases.spec.ts`, `buildings.spec.ts`,
  `sidebar-navigation.spec.ts`, `company-name-header.spec.ts`
- `docs/` : `api-external.md`, `migrations-idempotence-audit.md`, `manual/fr/chapitres/utilisateur/`
  (`factures-recurrentes.tex`, `premiers-pas.tex`, `exports-de-souverainete.tex`), `manual/fr/chapitres/administration/`
  (`mise-a-jour-de-kesh.tex`, `sauvegarde-et-restauration.tex`, `securite.tex`)
- `_bmad-output/implementation-artifacts/` : cette fiche, `sprint-status.yaml`


Lot A
- `frontend/src/routes/(app)/+layout.svelte`, `frontend/src/routes/(app)/leases/+page.svelte`
- `frontend/src/routes/(app)/layout-menu-loyers.test.ts` (neuf), `frontend/src/routes/(app)/leases/leases-list-page.test.ts`,
  `frontend/src/lib/shared/utils/sidebar-accordion.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts`,
  `frontend/src/lib/shared/i18n-replis-objets.test.ts`
- `frontend/tests/e2e/helpers/menu.ts` (neuf), `frontend/tests/e2e/leases.spec.ts`,
  `frontend/tests/e2e/sidebar-navigation.spec.ts`, `frontend/tests/e2e/company-name-header.spec.ts`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/` : `factures-recurrentes.tex`, `bienvenue-dans-kesh.tex`, `premiers-pas.tex`
- `_bmad-output/implementation-artifacts/` : cette fiche, `sprint-status.yaml`
