# Story 82-1 : Assistant de TVA côté serveur

Status: split

<!-- Fiche mère, découpée dès sa création (2026-12-05) par la règle de splitting préventif (`CLAUDE.md`, § Règle de
     splitting préventif) : voir § « Découpage ». Les filles portent les critères, les tâches et les notes de
     développement ; cette fiche garde ce qui leur est commun (dépendances, contexte, choix, questions). -->

**Epic** : 82 — Saisie assistée et recodage (fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md` ;
conception § 12, section *TVA-2*, ligne 2.1). **Branches** : `story/82-1a-assistant-tva-route` puis
`story/82-1b-assistant-tva-ecran`, parties de `epic/82-saisie-recodage`. **Issues** : refs #396 (points b et c pour la
saisie manuelle ; #396 se ferme en TVA-5.5, conception § 12 *Récapitulatif* : aucun mot-clé de fermeture, ni dans les
commits ni dans les PR de cette story). **Migration** : aucune. **Type de release** : `c` (route neuve, aucune rupture
du contrat de l'API, conception § 9.2 ligne TVA-2).

## Découpage (2026-12-05)

| Fille | Fichier | Contenu | Modules (crates Rust et paquets npm) |
|---|---|---|---|
| **82-1a** — la route de l'assistant | `82-1a-assistant-tva-route.md` | fonction pure de calcul (`kesh-core`), route `POST /api/v1/journal-entries/vat-assistant` qui **propose** des lignes codées sans rien écrire, refus, `docs/api-external.md`, registres de structure des routes | `kesh-core`, `kesh-api`, `kesh-i18n` (et `kesh-db` seulement si T0 constate qu'une lecture manque) — **trois, au plus quatre** |
| **82-1b** — l'écran de l'assistant | `82-1b-assistant-tva-ecran.md` | `VatPurchaseAssistant.svelte` remplacé par un assistant Achat / Vente qui appelle la route, le calcul frontal (`vat-purchase.ts`) retiré, manuel FR, E2E, captures | `frontend`, `kesh-i18n` — **deux** |

**Motif** : d'un tenant, la story touche **cinq** modules (`kesh-core`, `kesh-db` probable, `kesh-api`, `kesh-i18n`,
`frontend`) plus le manuel, et deux métiers sans lien de code (un calcul fiscal neuf, et le remplacement d'un composant
de saisie que trois epics ont retouché : 18-1c, 36-3, 37-3b, 53-1a, 78-3, et 81-5a à venir). La borne de cinq modules est
atteinte, et la story mêle deux revues de natures différentes ; la découpe en route puis écran est celle des stories
81-1 (81-1a / 81-1b), 81-2 et 81-4 / 81-5, dont la conception elle-même s'inspire. **Ordre** : 82-1a, puis 82-1b (l'écran
appelle la route). Chacune se revoit et se fusionne seule dans la branche de l'epic.

## Dépendances

Chaque dépendance est **relue au code à l'étape T0** de la fille qui l'emploie ; ce qui n'existe pas encore sur la
branche se cite par la fiche qui le promet.

| Story | Ce que 82-1 en attend | Employée par | État au 2026-12-05 |
|---|---|---|---|
| **81-1a** (codes TVA, serveur) | `vat_codes` (`kind`, `rate_category`, `valid_*`, `deductible_pct`, `active`), `VatCode::kind()` / `methods()` (`crates/kesh-db/src/entities/vat_code.rs:22`, `:42`, `:47`), équivalences, `vat_codes::find_by_id_for_company` et `equivalences_of_in_tx` (`crates/kesh-db/src/repositories/vat_codes.rs:108`, `:124`) | 82-1a | **fusionnée** sur la branche (lue au code) |
| **81-2a** (taux à la date) | `vat_rates::find_for_category_at_date` (`crates/kesh-db/src/repositories/vat_rates.rs:226`, aujourd'hui sur le pool seul), prédicat daté unique | 82-1a | **fusionnée** |
| **81-3** (réglages par année) | `vat_settings::status_at` / `status_at_on` (`crates/kesh-db/src/repositories/vat_settings.rs:69`, `:82`) → `StatutTva::{NonAssujetti { motif }, Assujetti { reglage, … }}` (`crates/kesh-core/src/accounting/vat_settings.rs:456`), dont `reglage.method` et **`reglage.prices_include_vat`** (`:264`) ; `GET /api/v1/vat-settings/status?date=` et son client `getVatStatus` (`VatStatusResponse.setting.pricesIncludeVat`, `frontend/src/lib/features/vat-settings/vat-settings.types.ts:35`) | 82-1a, 82-1b | **fusionnée** |
| **81-4a** (ligne codée, schéma) | `LineVat`, `VatLineRole` (`kesh-core/src/accounting/vat_lines.rs`, créé par 81-4a), objet `vat` des lignes au `POST` (`VatLineRequest` `{ codeId, role, group, baseAmount? }`), rôles de compte `VatPayable`, `VatRecoverable` | 82-1a (forme des lignes proposées), 82-1b (lignes envoyées) | code **en revue** sur `story/tva1-4a-ligne-codee-schema` (lu par `git show`), non fusionné |
| **81-4b** (contrôles, proposition) | `vat_lines::proposer_code` (AC-2), `vat_lines::controler_lignes` (AC-2, AC-4, AC-5 : refus `VAT_*` et avertissements `VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`), `vat_lines::scinder_tva` (AC-2 ; part non déductible au compte de la charge, ligne ordinaire sans code, C-4-18), `find_for_category_at_date` rendu générique sur l'exécuteur (AC-5), `accounts::find_by_id_in_company` rendu générique (AC-3), `DbError::VatLineRefused` et la table `vat_line_db_refusal` (AC-4, transport), route `GET /api/v1/vat-codes/proposal` (AC-3) | 82-1a (fonctions, refus), 82-1b (proposition à l'écran) | fiche **drafted** (validation P3 terminée, 0 MEDIUM), non développée |
| **81-5a** (formulaire codé) | colonne de code et `LineDraft` porteur de `vat` (AC-7), statut et taux à la date dans le formulaire (AC-2), module `vat-lines.ts` (AC-4, qui réemploie `lineVatAmount`), refus sous la ligne (AC-8), et **AC-9** : l'assistant d'achat inchangé dans son calcul, ses lignes codées *après coup* par le formulaire — **82-1b remplace l'AC-9** (voir ci-dessous) | 82-1b | fiche **drafted**, non développée |
| **81-2b** (taux à la date, écrans) | AC-3 : l'assistant d'achat charge les taux **à la date** (`vat-rates-at-date.svelte.ts`) — **82-1b retire ce chargement** de l'assistant (il ne choisit plus un taux mais un code) | 82-1b | fiche **drafted** |
| **81-1b** (écran des codes) | feature `frontend/src/lib/features/vat-codes/` (types, client `GET /vat-codes`) pour le sélecteur de code | 82-1b | fiche **review** |
| **Epic 88** (gels) | **rien** : la route de 82-1a **n'écrit rien** ; l'écriture se fait par le `POST /api/v1/journal-entries` existant, qui porte déjà les gardes (verrou de période, exercice clos) et portera celles de l'Epic 88 (`edit_permission`, 88-2) | — | sans objet |

**Ce que 82-1b reprend ou remplace de 81-5a AC-9.** 81-5a code *après coup* les lignes que l'assistant frontal a
calculées (proposition demandée pour la charge, codage « ensemble ou pas du tout », renoncement quand
`deductiblePct` < 100 parce que l'assistant ne sait pas scinder). Avec 82-1, **le serveur rend des lignes déjà codées
et déjà scindées** : le codage tardif de l'AC-9 (appel asynchrone, repérage par `uid`, règles de réponse périmée)
**disparaît** ; 82-1b reprend de l'AC-9 la confirmation de remplacement du brouillon, l'insertion par `uid` frais (AC-7
de 81-5a) et le renoncement à coder quand le compte d'impôt préalable désigné n'a pas le rôle `VatRecoverable` —
devenu un refus de la route (82-1a, `VAT_ASSISTANT_TAX_ACCOUNT_MISSING`). Les tests de l'AC-9 de 81-5a qui portent sur
le codage tardif sont remplacés par ceux de 82-1b (liste à T0 de 82-1b).

**Si 81-5a n'est pas fusionnée au démarrage de 82-1b** : 82-1b ne démarre pas (l'écran insère des lignes codées que
le formulaire doit savoir porter, `LineDraft.vat`, AC-7 de 81-5a). La colonne *Dépend de* du fichier d'epic le dit déjà.

## Story

En tant qu'**utilisateur qui saisit à la main un achat ou une vente d'une société assujettie à la TVA**,
je veux **un assistant qui me propose, depuis le montant de la pièce et la TVA qu'elle porte, les lignes de l'écriture
déjà codées** (base, TVA, part non déductible, contrepartie) selon le réglage TVA de l'année,
afin que **la TVA déductible soit celle qui a été facturée** (art. 28 al. 1 LTVA, #396 c) et que **la logique de TVA
de la saisie manuelle vive au serveur** (#396 b), où les contrôles de 81-4b la jugent.

## Contexte

Conception finale de la TVA opposable (hors dépôt, citée « conception ») :

- **§ 0, principe 4** : méthode, convenu ou reçu, assujettissement et **convention de prix** se lisent à la date ; la
  saisie suit ce réglage. **Principe 6** : un appariement **propose**, l'utilisateur confirme.
- **§ 1.3** : ordre de proposition d'un code (saisi, article, défaut du compte, équivalent pour la méthode) ; **Kesh
  ne recalcule pas** la TVA facturée : un écart de plus d'un centime par ligne de base avertit sans refuser (risque 9,
  § 11 : un écart volontaire doit rester possible).
- **§ 1.4** : en TDFN et en taux forfaitaire, la ligne de vente porte un code d'activité en rôle `base`, pour le montant
  **TVA comprise**, et **aucune ligne de TVA**.
- **§ 3.1, déductibilité** : la part non déductible (`deductible_pct` < 100) va au compte de la charge, la part
  déductible au compte d'impôt préalable.
- **§ 12, TVA-2.1** : « l'assistant d'achat passe au serveur et écrit des lignes codées ; saisie *TTC + TVA facturée*
  ou *HT* selon l'année ; assistant de vente pour l'écriture manuelle ; le calcul frontal retiré ».
- **Issue #396** (relue dans `issues-tva.md`) : (b) l'assistant d'achat est purement frontal, `POST /journal-entries` ne
  connaît aucune logique TVA ; (c) la saisie se fait en HT et **recalcule** la TVA, alors que la déduction porte sur
  l'impôt facturé.

**L'existant, lu au code** (branche de l'epic, `4b904e8f6`) : l'assistant calcule tout au navigateur —
`lineVatAmount` (`frontend/src/lib/features/journal-entries/vat-purchase.ts:40-45`), `buildPurchaseVatLines`
(`:77-103`, trois lignes non codées), `purchaseVatEntry` (`:150-159`), la variante en devise
`foreignPurchaseVatEntry` (`:189-245`, Story 37-3b) — et `VatPurchaseAssistant.svelte` (441 lignes) choisit un **taux**
dans la liste des taux (`getVatRates`, `:9`, `:72-81`), jamais un code ; il désigne l'impôt préalable par le réglage de
facturation (`recoverableAccountId`, lu à `routes/(app)/journal-entries/+page.svelte:205`). Le formulaire le monte en
création seulement (`JournalEntryForm.svelte:993-1003`) et applique ses lignes par `applyAssistant` (`:578-596`), avec
confirmation de remplacement (`:598-622`, modale `:1523-1545`). Aucun assistant de vente n'existe.

**« Propose »** : la route de 82-1a **n'enregistre rien** ; elle rend un brouillon de lignes codées, que l'écran insère
dans le formulaire, où l'utilisateur les relit, les modifie au besoin et les enregistre par le `POST
/api/v1/journal-entries` habituel, qui les juge par les contrôles de 81-4b (choix C-82-1-1).

## Choix autonomes et questions produit

Choix pris par l'agent de fiche (contexte, option retenue, alternatives, réversibilité), reportés au registre
`epic-82-choix-autonomes.md` par l'orchestrateur.

- **C-82-1-1 — La route propose, elle n'écrit pas.** *Contexte* : la conception dit « l'assistant […] écrit des lignes
  codées » (§ 12) et « un appariement propose » (§ 0, principe 6). *Retenu* : `POST
  /api/v1/journal-entries/vat-assistant` calcule et rend les lignes codées et les avertissements, sans transaction
  d'écriture ni audit (patron des aperçus `POST …/fx-revaluation/preview`, `crates/kesh-api/src/lib.rs:1010-1011`, et
  `NoMatter` de `crates/kesh-api/tests/audit_route_registry.rs:705`) ; « écrire des lignes codées » s'entend des lignes
  que l'écran insère, enregistrées par l'utilisateur. *Alternatives* : route qui enregistre l'écriture d'un coup (un
  second chemin d'écriture de `journal_entry_lines`, à inscrire à l'inventaire des écrivains de l'Epic 88, sans relecture
  par l'utilisateur) ; calcul en `kesh-core` exposé au seul formulaire par WebAssembly (hors pile). *Réversible* : oui
  (une route d'enregistrement pourrait s'ajouter en appelant la même fonction).
- **C-82-1-2 — La convention de l'année fixe le mode de saisie, la TVA facturée se saisit dans les deux modes.**
  *Contexte* : « TTC + TVA facturée ou HT selon l'année » ; #396 c exige que la TVA déduite soit celle de la pièce.
  *Retenu* : `prices_include_vat` vrai → l'utilisateur saisit le **TTC** et la TVA facturée ; faux → le **HT** et la
  TVA facturée. Dans les deux modes, la TVA facturée est **facultative** : absente, la route la propose (HT × taux, ou
  extraite du TTC, arrondie au centime) et le dit (`vatSource: "computed"`) ; présente, elle est prise **telle quelle**
  (`vatSource: "invoiced"`), et un écart de plus d'un centime avec base × taux rend l'avertissement
  `VAT_AMOUNT_DEVIATION` de 81-4b sans refus. En TDFN et taux forfaitaire, le montant est toujours TVA comprise (§ 1.4),
  quelle que soit la convention. *Alternatives* : laisser l'utilisateur choisir le mode à chaque saisie (question
  Q-82-1-1) ; rendre la TVA facturée obligatoire (gêne les pièces sans TVA détaillée). *Réversible* : oui (champ
  `amountMode` facultatif à ajouter).
- **C-82-1-3 — Un seul assistant, Achat ou Vente.** *Retenu* : un panneau « Assistant TVA » avec un choix
  *Achat* / *Vente*, une route avec `kind: "purchase" | "sale"`. *Alternatives* : deux panneaux et deux routes
  (duplication du montage, des refus et des tests). *Réversible* : oui.
- **C-82-1-4 — Le compte de TVA est celui des réglages de facturation, contrôlé par son rôle.** *Retenu* : achat →
  `default_vat_recoverable_account_id`, vente → `default_vat_payable_account_id`
  (`crates/kesh-db/src/entities/company_invoice_settings.rs:27`, `:29`), comme l'assistant d'aujourd'hui ; la route
  refuse s'il n'est pas désigné ou si son rôle n'est pas `VatRecoverable` / `VatPayable` (le serveur juge la ligne `tax`
  par le rôle, C-4-17 de 81-4b ; 81-5a AC-9 renonce dans le même cas) — **seulement si une ligne de TVA est à poser**
  (C-82-1a-6 : une société en TDFN, ou une vente exonérée, n'a pas à désigner de compte de TVA). Le compte se choisit
  par **une seule fonction**, partagée avec 82-5a (décision C-82-0-5 ; nom et signature à l'AC-3 de 82-1a, C-82-1a-9). *Alternatives* : chercher le compte par son rôle
  (ambigu s'il y en a plusieurs) ; laisser l'utilisateur le choisir dans l'assistant (un champ de plus pour un réglage
  stable). *Réversible* : oui.
- **C-82-1-5 — Les devises restent une conversion à l'écran.** *Contexte* : l'assistant gère depuis 37-3b une charge ou
  une contrepartie en devise (TVA calculée en devise, ligne d'impôt préalable en CHF au même cours). *Retenu* : la route
  calcule dans **la devise de la pièce**, sans la connaître (montants abstraits) ; l'écran convertit ensuite chaque
  ligne au cours de l'assistant par les fonctions de `fx-lines.ts` existantes (`foreignChf`, `syncDerivedChf`), comme
  aujourd'hui. Le calcul de **TVA** quitte le navigateur, la **conversion** y reste. *Alternatives* : envoyer devise et
  cours à la route (la route referait `computeChf` et le cours proposé, dupliquant 37-3b côté serveur). *Réversible* :
  oui.
- **C-82-1-6 — La TVA extraite d'un TTC est une fonction neuve de `kesh-core`, à réemployer par 88-3.** *Retenu* :
  `vat_from_gross(ttc, taux)` = `ttc × taux / (100 + taux)` arrondi par `Money::round_to_centimes` (demi loin de zéro,
  `crates/kesh-core/src/accounting/vat.rs:40-44`, même arrondi que `line_vat_amount`), dans `accounting/vat.rs` ; la
  story 88-3 de la conception (TVA-8.3, prix TTC des documents) la réemploie au lieu d'en écrire une seconde.
  *Alternatives* : la placer dans `vat_lines.rs` (81-4a, 81-4b) — moins trouvable pour les documents. *Réversible* :
  oui.
- **C-82-1-7 — Montants positifs seulement.** *Retenu* : `amount` > 0 ; un avoir fournisseur ou une note de crédit
  se saisit au formulaire (sens inversé) ; écrit au manuel. *Alternatives* : un champ de sens (la conception ne le
  demande pas). *Réversible* : oui.
- **C-82-1-8 — Le découpage** : voir § *Découpage*.

**Questions produit** (la proposition est suivie en attendant) :

- **Q-82-1-1** — Le mode de saisie suit la convention de l'année (C-82-1-2). Faut-il permettre de le changer pour une
  saisie (un ticket TTC dans une année « HT ») ? *Proposition suivie* : non ; la TVA facturée se saisit dans les deux
  modes, ce qui couvre #396 c.
- **Q-82-1-2** — Le bouton « Ajouter la ligne de TVA » du formulaire (81-5a AC-4) calcule encore base × taux au
  navigateur (`lineVatAmount`, déplacée par 82-1b dans `vat-lines.ts`). Doit-il, lui aussi, passer par le serveur ?
  *Proposition suivie* : non dans 82-1 (la conception ne vise que l'assistant ; le serveur juge l'écart à
  l'enregistrement) ; à reprendre si le mainteneur veut une seule source de calcul.
- **Q-82-1-3** — Vente : la contrepartie proposée est libre (débiteur, banque, caisse). Faut-il, pour une vente au
  comptant, proposer le compte de caisse ou de banque par défaut ? *Proposition suivie* : non, champ libre.

## Notes de version

- **Assistant TVA (saisie manuelle)** : l'assistant d'achat devient l'**Assistant TVA**, *Achat* ou *Vente*. Il choisit
  un **code TVA** (proposé par le compte) au lieu d'un taux, et la saisie suit la convention de l'année : montant TTC
  ou HT, et la **TVA facturée** telle qu'elle figure sur la pièce (sinon Kesh la calcule). Les lignes insérées sont
  **codées** (base, TVA, part non déductible) ; en TDFN ou au taux forfaitaire, aucune ligne de TVA. Le calcul se fait
  au serveur (`POST /api/v1/journal-entries/vat-assistant`, qui n'enregistre rien). Sans migration.

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`, non interactif) et **découpée** à sa création en 82-1a (route) et
  82-1b (écran) : cinq modules d'un tenant, deux revues de natures différentes. Choix C-82-1-1 à C-82-1-8, questions
  Q-82-1-1 à Q-82-1-3. Dépendances relues au code de `4b904e8f6` (81-1a, 81-2a, 81-3), au code de 81-4a sur sa branche
  (`d8b50bd2a`, par `git show`) et aux fiches de 81-4b, 81-5a, 81-2b, 81-1b.
- 2026-12-05 — Validation P3 de 82-1a : C-82-1-4 alignée sur C-82-1a-6 (compte de TVA jugé seulement si une ligne de
  TVA est à poser) et sur la décision C-82-0-5 (une seule fonction, partagée avec 82-5a, C-82-1a-9).
