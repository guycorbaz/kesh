# Story 82-3 : Recodage — défauts des comptes et application aux lignes (fiche mère)

Status: split

<!-- Fiche écrite le 2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur
     `epic/82-saisie-recodage` à `e23b2671d`. Découpée dès la fiche (règle de splitting préventif, choix C-82-3-1) :
     filles `82-3a-recodage-defauts-des-comptes.md`, `82-3b-recodage-application-serveur.md`,
     `82-3c-recodage-application-ecran.md`, même dossier. Les lignes citées valent à `e23b2671d` pour la branche de
     l'epic, à `816e77980` pour `epic/tva-8-gels` et à `d8b50bd2a` pour `story/tva1-4a-ligne-codee-schema` ; elles se
     relisent à T0 de chaque fille. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 0 (principes 3 et 6), § 1.2, § 1.3,
§ 7.2, § 7.3, § 8 (points 1, 2 et 4), § 9.2 (ligne TVA-2 : « route de recodage »), § 11 (risques 5, 7 et 8), § 12 (ligne
TVA-2.3). **Issues** : aucune. **Migration** : **aucune** — une migration exigée par l'une des filles serait un défaut de
la fiche. **Type** : ajouts au contrat de l'API (routes neuves), release `c`.

## Story (périmètre d'ensemble)

En tant qu'**utilisateur d'une société qui devient assujettie, ou qui l'était avant que Kesh code les lignes**, je veux
que Kesh **me propose un code TVA par défaut pour chaque compte** (que j'accepte, corrige ou laisse vide), puis qu'il
**liste les lignes sans code** d'une période et de comptes choisis avec le code qu'il propose, et que ma confirmation
**les recode par lots**, afin que **le décompte de TVA tiré du grand livre (TVA-3) compte aussi les écritures passées
avant le codage** — sans qu'aucune donnée ne soit migrée ni aucun code posé sans mon accord (conception, « aucune donnée
de TVA n'est migrée : … un assistant de recodage propose les codes, que l'utilisateur confirme »).

## Découpage (règle de splitting préventif, appliquée dès la fiche)

La story entière toucherait **cinq modules** (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend`) — à la
borne — mais porterait **deux fonctionnalités distinctes, chacune avec son serveur et son écran** : quatre routes, deux
écrans, un lot à points de sauvegarde, une lecture paginée des lignes sans code, une lecture des gels en lot. Le
mainteneur demande « pas de story trop longue ni trop complexe » (`CLAUDE.md`, § *Travailler à plusieurs
développeurs*) ; la fiche se découpe donc (C-82-3-1) :

| Fille | Contenu | Modules | Dépend de (exigée) |
|---|---|---|---|
| **82-3a** — Défauts des comptes | proposition d'un code par défaut par compte (règle générique par type et rôle, affinée par une **indication du plan livré**) ; `GET /api/v1/accounts/vat-defaults/proposals`, `POST /api/v1/accounts/vat-defaults` (lot, `{ accepted, failed }`) ; page *Plan comptable → Codes TVA par défaut* | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` (5) | 81-4a, 81-1a ; 81-1b, 81-5b (écran) |
| **82-3b** — Application aux lignes, serveur | première année assujettie réglée ; lignes sans code d'une période et de comptes choisis, avec code proposé (équivalences comprises), verdict des gels et contrôles de TVA à blanc ; `GET /api/v1/vat-recoding/lines`, `POST /api/v1/vat-recoding/apply` (lot borné, une transaction, un point de sauvegarde par écriture, geste de 82-2) | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` (4) | 82-2, 81-4a, 81-4b, 81-3, 81-2a, 88-2 |
| **82-3c** — Application aux lignes, écran | page *Paramètres → TVA → Recoder les écritures* : filtres, aperçu par écriture, correction du code d'une ligne, sélection, accusé, application par lots, résultat | `frontend`, `kesh-i18n` (2) | 82-3b ; 81-1b, 88-2 (libellés des causes) |

Ordre : 82-3a et 82-3b se développent **en parallèle** (fichiers distincts : `accounts.rs` d'un côté, un module neuf
`vat_recoding.rs` de l'autre) ; 82-3c suit 82-3b. 82-3b **n'exige pas** 82-3a : un défaut de compte se pose aussi par
l'écran des comptes de 81-5b ; mais la recette de bout en bout (E2E de 82-3c) enchaîne les deux, et le manuel les
présente dans cet ordre (conception § 8, points 1 puis 2).

Chaque fille porte ses Dépendances, ses AC, ses tâches (T0 de relecture), ses Dev Notes, ses Notes de version et ses
choix (`C-82-3a-<k>`, `C-82-3b-<k>`, `C-82-3c-<k>`). Cette fiche mère ne se développe pas.

## Dépendances (vue d'ensemble ; le détail est dans chaque fille)

| Story | Ce que le recodage en attend | État au 2026-12-05 |
|---|---|---|
| **81-1a** (codes, équivalences, jeu suisse) | `vat_codes` et `vat_code_equivalences` ; `JEU_SUISSE` (`crates/kesh-core/src/accounting/vat_codes.rs:392`, codes `VN`, `400N`, `405N`, `900`, `910`…) ; `vat_codes::list_by_company` (`crates/kesh-db/src/repositories/vat_codes.rs:53`), `list_equivalences_by_company` (`:73`) | **fusionnée** (statut `done`) |
| **81-2a** (taux à la date) | le prédicat daté unique des taux, lu par les contrôles à blanc de 82-3b | **fusionnée** |
| **81-3** (réglages par année) | `vat_settings::load_for_company` (`crates/kesh-db/src/repositories/vat_settings.rs:31`), `status_at_on` (`:82`) ; `couverture` et `statut_a_la_date` (`crates/kesh-core/src/accounting/vat_settings.rs:339`, `:469`) | **fusionnée** (`done`) |
| **81-4a** (ligne codée, schéma) | `accounts.default_vat_code_id`, `DefaultVatCodeChange`, `accounts::update_in_tx` qui le juge (`check_default_vat_code_in_tx`) ; colonnes `journal_entry_lines.vat_*`, `LineVat`, `VatLineRole` | code **en revue** sur `story/tva1-4a-ligne-codee-schema` (fiche `review`), non fusionnée |
| **81-4b** (proposition, contrôles) | `vat_lines::proposer_code` (AC-2 de sa fiche), `controler_lignes`, la fonction de dépôt qui l'enveloppe ; route `GET /vat-codes/proposal` (AC-3, patron de lecture) | fiche **`drafted`** |
| **81-5b** (écran des comptes) | champ *Code TVA par défaut*, `defaultVatCodeId` dans `accounts.types.ts` | fiche **`drafted`** |
| **81-1b** (écran des codes) | feature `frontend/src/lib/features/vat-codes/` (`listVatCodes`, `codeLabel`) | code **en revue** (`review`) |
| **82-2** (geste « attributs de ligne ») | `line_attributes::apply_in_tx` (AC-9 de sa fiche), refus `LINE_ATTRIBUTES_CLOSED_PERIOD(_ADMIN_ONLY)`, audit `journal_entry.line_attributes_changed` | fiche **`drafted`** |
| **88-2** (le plus strict l'emporte) | `freezes::{edit_permission, gels_from_facts, Gesture::VatAttributes}`, lecture des faits d'écran (`screen_freeze_facts`, `crates/kesh-db/src/repositories/journal_entries.rs:1926` sur `epic/tva-8-gels`), `GestureVerdictResponse` (`crates/kesh-api/src/routes/journal_entries.rs:299`), `freezeCauseLabel` (`frontend/src/lib/features/journal-entries/edit-permission-messages.ts:17`) | **done** sur `epic/tva-8-gels`, ni dans `main` ni dans la branche de l'epic |

## Notes de version (assemblées depuis les filles)

Voir les sections *Notes de version* de 82-3a, 82-3b et 82-3c.

## Choix autonomes et questions produit (de la fiche mère)

### Choix

- **C-82-3-1** — **Découpage en trois filles** (défauts des comptes, serveur + écran ; application, serveur ; application,
  écran). Contexte : cinq modules, deux fonctionnalités, quatre routes, deux écrans ; la conception elle-même sépare
  les points 1 et 2 du § 8. Alternatives : une story unique sous dérogation (cinq modules, « à la borne ») — écartée :
  la taille, non le nombre de modules, est ce que la règle vise ; deux filles (serveur / écran) — écartée : les défauts
  des comptes sont petits et autonomes, leur écran est une page de lot qui n'a rien de commun avec celle des lignes.
  Réversible : 82-3a peut se fondre dans 82-3b si l'orchestrateur le préfère, sans changer l'API.
- **C-82-3-2** — **La proposition par classe est générique** : elle se tire du **type** et du **rôle** du compte
  (produit → vente au taux normal ; charge → impôt préalable sur le matériel ; actif, passif, compte de TVA → aucun),
  puis s'affine par une **indication portée par le plan livré** (`vatDefault` dans `assets/charts/*.json` : comptes
  d'immobilisations → investissements ; salaires, assurances, amortissements, charges financières… → aucun ;
  cotisations des membres d'une association → prestations exclues 230 (validation P2 de 82-3a, C-82-3a-14) ; dons et
  subventions d'une association → hors champ 910 et 900), reconnue seulement sur un compte **resté tel que le plan l'a
  posé** (même numéro, même type, même nom dans l'une des quatre langues du plan). Kesh ne déduit jamais un code d'un
  numéro seul (`chart_of_accounts/mod.rs`, « Aucune logique applicative ne doit déduire un rôle d'un numéro ») ; un
  plan comptable propre à l'utilisateur, ou un compte renuméroté ou renommé, reçoit la règle générique. Détail : 82-3a,
  C-82-3a-1 à C-82-3a-3.

### Questions produit

- **Q-82-3-1** — Les indications des trois plans livrés (table de 82-3a, AC-2) sont une lecture comptable à confirmer
  par le mainteneur (cotisations des membres d'une association — proposées en prestations exclues `230` depuis la
  validation P2 de 82-3a —, loyers ; et, d'après les validations P1 et P2 de 82-3a, les réductions de produit 3800 et
  3805, la formation continue 6750 de `independant`, les comptes de différence de change, les produits financiers 6950,
  les produits extraordinaires 8000 et les autres charges de personnel 5800 : Q-82-3a-2). Elles ne sont que des
  propositions : l'utilisateur les corrige compte par compte.

## Change Log

- 2026-12-05 — Fiche créée et découpée dès la fiche (agent de fiche, mode non interactif) : trois filles 82-3a (5
  modules), 82-3b (4), 82-3c (2), statut `split` ; choix C-82-3-1, C-82-3-2 ; question Q-82-3-1.
- 2026-12-05 — Validation P2 de 82-3a : C-82-3-2 et Q-82-3-1 complétées (cotisations des membres d'une association en
  prestations exclues `230`, C-82-3a-14 ; comptes 6950, 8000, 5800 à confirmer).
