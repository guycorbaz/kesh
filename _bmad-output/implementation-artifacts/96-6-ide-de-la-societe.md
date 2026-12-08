# Story 96-6-ide-de-la-societe : l'administrateur ajoute, corrige ou efface le numéro IDE de la société dans Paramètres, avec le contrôle de l'assistant

Status: drafted

*Fiche rédigée le 2026-12-08 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Worktree `kesh-96-6`, branche `story/96-6-ide-de-la-societe`, partie de `epic/96-corrections-p2` (puis `origin/main` fusionné au `5876f60d3`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1959 (P2, `bug`, retenue par Guy pour la v0.26.0 le 2026-12-08)**. Modèle de forme : `96-4-comptes-bancaires-relecture-perimee.md`. **Aucune migration.***

## Story

En tant qu'administrateur qui a sauté le numéro IDE à l'assistant de premier démarrage, s'y est trompé, ou ne l'a reçu que depuis, je veux **ajouter, corriger ou retirer ce numéro dans *Paramètres***, avec le même contrôle que l'assistant, pour qu'il s'imprime correctement sur mes documents.

## Ce qui se lit au code

Relu sur la tête de la branche (`origin/main` fusionné), le 2026-12-08. L'issue est **confirmée** : ouverte, `bug`, `P2`, aucune issue voisine (recherche `--state all` faite par l'auteur de l'issue ; relue à T0).

**Où l'IDE s'écrit** (ensemble clos, `grep -rn "ide_number" crates/*/src` hors tests) :

| Site | Fichier:ligne | Remarque |
|---|---|---|
| assistant, étape 5 | `kesh-api/src/routes/onboarding.rs:560-567` (contrôle), `:1783` (`changes.ide_number = coords.ide_number`) | **seule écriture utilisateur** de l'IDE de la société ; vide ou blanc devient `None` |
| création de la société | `kesh-db/src/repositories/companies.rs:63` (`NewCompany`) | amorçage (société provisoire, démonstration) |
| démonstration | `kesh-seed/src/lib.rs:254` (`CHE109322551`) | donnée de démonstration |
| restauration, import d'installation | `kesh-db/src/backup.rs` (colonne `ide_number` de la sauvegarde) | recopie la ligne, ne la valide pas |
| les quatre routes de réglages | `kesh-api/src/routes/companies.rs:169` (e-mail), `:307` (coordonnées), `:389` (adresse), `:564` (nom) | **recopient** `company.ide_number.clone()` : `CompanyUpdate` est un remplacement complet (`companies.rs` du repository, `update_in_tx` `:852`, `UPDATE … ide_number = ?` `:916`, `.bind` `:931`) |

**Où il se lit** (même relevé, `ide_number` / `creditor_ide` / `.ide`) :

- **PDF d'une facture, d'un avoir, d'un rappel** : `invoice_pdf_service.rs:587` (`entete_de_la_societe`, **seule** lecture d'en-tête, gardée par un test statique), `:537` (`creditor_ide: entete.ide`), `credit_notes.rs:278`, rendu `kesh-qrbill/src/pdf.rs:566` (ligne `invoice-pdf-ide`, **omise quand vide**). Le PDF imprime la forme **normalisée** stockée (`CHE109322551`), non la forme à séparateurs : fait existant, hors fiche.
- **Écran** : `GET /companies/current` (`CompanyJson.ide_number`, `companies.rs:48`, `:99`) ; *Paramètres* l'affiche en lecture seule, **seulement s'il existe** (`frontend/src/routes/(app)/settings/+page.svelte:920-925`).
- **Export global** : `exports/csv_tables.rs:210`, `:246`, `:492`, `:524` (colonne `ide_number` des tables) ; **sauvegarde** : voir ci-dessus.
- **Ne le lisent pas** (relevé négatif, `grep` sur `kesh-report/src`, `kesh-payment/src`, `kesh-reconciliation/src`, `kesh-core/src`, `mcp/outils`) : la **QR-facture** (le payload SIX n'a pas d'IDE : seul le PDF l'imprime), le **décompte de TVA**, **pain.001**, les rapports, le serveur **MCP** (`mcp/outils/contacts.rs:161` parle de l'IDE d'un *contact*, pas de la société). Un changement d'IDE de la société **ne touche donc ni un total, ni une écriture, ni un fichier de paiement, ni un décompte déposé**.

**Comment il est validé et stocké.**

- Contrôle : `kesh_core::types::CheNumber::new` (`kesh-core/src/types/che_number.rs:39` : normalisation majuscules, séparateurs, suffixe `MWST`/`TVA`/`IVA` ôtés, puis **clé de contrôle**), appelé par l'assistant (`onboarding.rs:560-567`, message `Numéro IDE invalide : …` servi tel quel, #832) et par les contacts (`contacts.rs:327-337` `validate_optional_ide`, message « Numéro IDE suisse invalide (format ou checksum) »). Le frontend ne contrôle que la forme (`contact-helpers.ts:25-31`, sans la clé).
- Stockage : `companies.ide_number VARCHAR(15) NULL` (`migrations/20260404000001_initial_schema.sql:8`), **`UNIQUE` global** `uq_companies_ide_number` (`:15`), **`CHECK`** `^CHE[0-9]{9}$` (`:21`) ; `NULL` autorisé (société sans IDE, et plusieurs `NULL` coexistent). La forme stockée est `CHE` + 9 chiffres. Aucune migration n'est nécessaire.

**L'écran et la route qui modifient la société** (patron des quatre blocs de réglages) :

- Routes `PUT /api/v1/companies/current/{email,contact-details,address,name,currency-settings}` (`kesh-api/src/lib.rs:521-547`, bloc `admin_routes` `:332`, gardes `require_admin_role` `:621` et **`require_not_pat`** `:628` : Administrateur en session, **jamais** une clé d'API). Chacune : corps avec `version`, lit la société, **reconstruit un `CompanyUpdate` complet** depuis l'état courant, `companies::update_in_tx` sous **verrou optimiste** (`409 OPTIMISTIC_LOCK_CONFLICT`), **court-circuit no-op** (KF-004 : rien d'écrit, `version` inchangée, pas d'audit), et, quand `version` a bougé, **audit** `company.updated` (`entity_type company`) dont `details` ne porte que les champs touchés `{before, after}` (`companies.rs:198-215`, `:416-436`, `:582-595`). Le nom se juge **avant** la lecture de la société (400 avant 409, `:551-556`).
- Écran : section *Organisation* de `settings/+page.svelte` ; les blocs e-mail, nom, coordonnées, adresse sont des éditions **en ligne** (bouton *Modifier*, champ, *Enregistrer*/*Annuler*), version et conflit de version relus (`reloadAfterConflict`, `:122`, avis `CompanyConflictNotice`). Le bloc *multi-devises* (`features/settings/CurrencySettingsSection.svelte`, props `company`, `isAdmin`, `onSaved`, appel `+page.svelte:1085-1089`) est, lui, un **composant à part** qui relit la société sur un 409 par `fetchCompanyCurrent`.
- Refus existants à reproduire : 400 de forme avant 409 ; 409 sur version périmée ; 403 pour tout rôle non administrateur, et pour une clé d'API (`admin_pat_denied_e2e.rs:91-98`, liste à compléter).

**Ce que changer l'IDE fait aux pièces déjà émises** (le risque principal) :

- **Une facture dont le PDF est figé ne change pas** : `issued_invoice_pdf::get_or_freeze` (`issued_invoice_pdf.rs:95`) relit le fichier et vérifie son SHA-256 ; le PDF se fige au **premier téléchargement ou envoi** (manuel `facturation.tex:582-602`, R212). Un administrateur peut **refiger** explicitement (`refreeze`, `:238`, route `POST /invoices/{id}/pdf/refreeze`, `lib.rs:582`) : le nouveau PDF prend alors l'IDE du moment, **geste voulu, tracé avec les deux empreintes**.
- **Ce qui se produit à neuf prend l'IDE du moment** : une facture validée **jamais téléchargée ni envoyée** (elle se fige avec « les données du moment », R212), les **avoirs** (`get_credit_note_pdf`, `credit_notes.rs:306` : rendus à chaque requête, non figés) et les **rappels** (régénérés à chaque envoi, R217). C'est **déjà le comportement du nom et de l'adresse** (`companies.rs:361-375` : « Une facture au PDF déjà figé ne change pas » ; manuel `facturation.tex:389`, R119-R120). Corriger un IDE faux ou absent sur ces documents est **le but** de l'issue : le changement n'est pas muet, il se lit au journal d'audit (valeur avant, valeur après) et se dit au manuel.
- **Décompte de TVA déposé, lots de paiement, écritures** : aucun ne lit l'IDE (relevé négatif ci-dessus). Rien à protéger.

**L'effacement.** Le champ est facultatif à l'assistant (vide devient `None`, `onboarding.rs:560-567`) et la colonne est `NULL`able. L'effacer **omet la ligne IDE** des PDF produits ensuite (`pdf.rs:566`, test de vacuité) et ne change aucun total. Il est **permis**, avec le même geste (champ vidé), et l'audit garde l'ancienne valeur.

## La variante retenue (la plus simple qui ne fausse rien)

**V. Une route dédiée et un composant d'écran à part, calqués sur le nom et sur le multi-devises ; aucun automatisme sur les pièces.**

1. **Route** `PUT /api/v1/companies/current/ide`, dans `admin_routes` (même bloc que `/name`, donc mêmes gardes), corps `{ "ideNumber": string | null, "version": int }`. `ideNumber` absent, `null`, vide ou blanc : **effacement** (`None`). Sinon `CheNumber::new` (le contrôle de l'assistant : forme **et** clé), message `Numéro IDE invalide : …` servi tel quel, 400, **avant** la lecture de la société. `CompanyUpdate` reconstruit depuis l'état courant, seul `ide_number` change ; `update_in_tx` ; audit `company.updated` `{before:{ide_number}, after:{ide_number}}` **seulement si `version` a bougé** ; réponse 200 `CompanyJson`.
2. **Écran** : un composant `features/settings/CompanyIdeSection.svelte` (props `company`, `isAdmin`, `onSaved`, comme `CurrencySettingsSection`), qui **remplace** le bloc `{#if data.company.ideNumber}` de `+page.svelte:920-925` par **une seule balise** ; il montre l'IDE formaté (`formatIdeNumber`) ou « Non renseigné », et, pour l'administrateur, *Ajouter* / *Modifier* en ligne ; les autres rôles ne voient la ligne que si elle existe, comme aujourd'hui.
3. **Aucun effet sur les pièces** : pas de refigeage automatique, pas d'avis par facture. Le PDF figé garde son IDE ; le texte d'aide de l'écran le dit (« Un PDF déjà figé ne change pas », phrase déjà employée pour l'adresse) ; le manuel dit ce qui se régénère et renvoie au *refigeage* pour qui veut corriger un PDF figé.

*Écartées* : **(a) un champ IDE dans la route `/name` ou `/address`** : mêle deux règles de contrôle et deux traces d'audit, et agrandit le conflit avec les epics qui touchent ces blocs ; **(b) un quatrième bloc en ligne dans `+page.svelte`** (`~120` lignes de `$state` et de conflit dans la page que l'Epic 91 redécoupe) : plus de conflit pour le même résultat ; **(c) refiger automatiquement les factures figées** : fabriquerait une pièce qui n'a pas été émise (règle de `issued_invoice_pdf.rs:13-16`) ; **(d) interdire la correction dès qu'une facture est émise** : l'issue demande l'inverse, et l'IDE n'entre dans aucun calcul.

## Décisions

- **D1 (orchestrateur, choix technique)** : variante V ci-dessus. Le sort des factures déjà émises, que l'issue renvoie à la fiche : **figées inchangées, le reste à l'IDE du moment, refigeage seulement par le geste existant**.
- **D2** : la route juge la forme **et** la clé, comme l'assistant et les contacts ; l'écran ne contrôle que la forme (`validateIdeFormat`), le serveur fait autorité (le refus s'affiche, la saisie reste).
- **D3** : l'effacement est permis (voir *Questions*, Q1).
- **D4** : une **collision d'unicité** (`uq_companies_ide_number`) entre deux sociétés d'une même installation rend le `409` générique existant (`errors.rs:5602`, « ressource déjà existante ») : **angle mort assumé**, écrit au manuel ; Kesh sert une société par installation (`isolation-des-donnees-par-societe.tex`, note de version actuelle).
- **D5** : messages du serveur en français littéral, comme les routes sœurs (limite tracée par #710) ; messages d'écran aux quatre locales.

## Critères d'acceptation

1. **Ajout.** Société sans IDE ; l'administrateur saisit `CHE-109.322.551` (ou `CHE109322551`, ou avec suffixe `MWST`) ; `PUT …/ide` rend 200 ; `GET /companies/current` rend `ideNumber: "CHE109322551"` (forme normalisée) ; `version` +1. Rouge sur `main` (la route n'existe pas : 404/405).
2. **Correction.** Société avec IDE ; un autre IDE valide le remplace ; l'ancien n'est plus lu nulle part.
3. **Effacement.** `ideNumber: null`, `""` et `"   "` mettent la colonne à `NULL` ; le PDF produit ensuite n'a plus la ligne IDE ; l'audit garde l'ancienne valeur.
4. **Contrôle identique à l'assistant.** Un numéro de forme fausse ou de **clé fausse** est refusé en 400 avec le message `Numéro IDE invalide : …` ; `version` et colonne inchangées, aucun audit. Cas : `CHE-123.456.789` (clé fausse), `CHE12345`, `ABC109322551`, caractères invisibles, valeur de plus de 15 caractères.
5. **Verrou optimiste.** Version périmée : `409 OPTIMISTIC_LOCK_CONFLICT`, rien d'écrit. Un numéro invalide à version périmée est un **400** (la forme se juge avant).
6. **No-op.** Le même IDE (même sous une autre écriture : `CHE-109.322.551`) rend 200 **sans** incrémenter `version`, **sans** audit.
7. **Audit.** Un changement effectif écrit **une** ligne `company.updated` dont `details` = `{ "before": {"ide_number": …}, "after": {"ide_number": …} }` (clé absente jamais confondue avec `null` : l'ajout porte `before.ide_number = null`).
8. **Droits.** Comptable, Consultation : 403 ; **clé d'API : 403** (route ajoutée à `admin_pat_denied_e2e.rs`) ; non connecté : 401.
9. **Aucune autre donnée de la société ne bouge** : nom, prénom, nom de famille, adresse, e-mail, téléphone, site, devises, `is_stub` inchangés après un changement d'IDE (comparaison avant/après de tous les champs).
10. **Pièces émises.** (a) Une facture au **PDF figé** garde ses octets et son SHA-256 après changement de l'IDE ; (b) une facture validée **non figée** prend le nouvel IDE à son premier rendu ; (c) un **avoir** et un **rappel** produits ensuite portent le nouvel IDE ; (d) **aucun** total, aucune écriture, aucun décompte de TVA, aucun fichier pain.001 ne change (comparaison avant/après sur la même base).
11. **Écran.** (a) L'administrateur voit toujours la ligne *IDE* de la section *Organisation* : valeur formatée `CHE-109.322.551`, ou « Non renseigné » avec *Ajouter* ; *Modifier* la rend éditable en ligne ; *Enregistrer* envoie la valeur normalisée ; (b) un refus du serveur s'affiche sous le champ et **la saisie reste** ; (c) un 409 relit la société, garde la saisie, met la version à jour et le dit ; (d) les autres rôles voient la ligne seulement si l'IDE existe, **sans bouton** ; (e) pendant l'envoi, champ et boutons sont inactifs ; (f) l'aide dit « Un PDF déjà figé ne change pas ».
12. **Assistant inchangé** : `POST /onboarding/coordinates` valide et écrit comme avant (garde de non-régression, tests existants intacts).
13. **Mutations** : (M1) retirer l'appel `CheNumber::new` ; (M2) écrire `company.ide_number.clone()` au lieu du nouvel IDE ; (M3) écrire l'audit sans test de `version` ; (M4) déplacer le contrôle de forme après la lecture de la société ; (M5) retirer `require_not_pat` (via la route dans le bloc voisin) ; (M6) afficher *Ajouter* aux non-administrateurs ; (M7) ne pas relire la société sur 409. Chacune fait rougir au moins un test **nommé**.
14. **Manuel, notes de version, quatre locales** : § T6, T5, T4.

## Tâches

*Test rouge d'abord, commité rouge, puis le correctif.*

- **T0. Reprise.** Rebaser `story/96-6-…` sur l'epic. Relire `gh issue view 1959` (état, commentaires) et `gh issue list --state all --search "IDE société"` : aucune issue ne couvre déjà ce point. **Recoupements (§ plus bas)** : relire `origin/main` et les branches d'epic poussées (`git log -p origin/epic/* -- 'frontend/src/routes/(app)/settings/+page.svelte' crates/kesh-api/src/routes/companies.rs crates/kesh-api/src/lib.rs`) ; dire au Dev Agent Record ce qui a bougé.
- **T1. Tests rouges** : Rust `kesh-api/tests/company_ide_e2e.rs` (patron de `company_address_e2e.rs`) : AC 1 à 10 ; `admin_pat_denied_e2e.rs` : la ligne `("PUT", "/api/v1/companies/current/ide")` (AC 8) ; Vitest `features/settings/CompanyIdeSection.test.ts` et `settings-page.test.ts` : AC 11 ; garde de non-régression de l'AC 12 (tests d'assistant existants, nommés au Dev Agent Record). **AC 10 (d)** se prouve sur une base peuplée : totaux et écritures relus avant et après.
- **T2. Serveur.** `routes/companies.rs` : `UpdateCompanyIdeRequest`, `update_company_ide` (patron de `update_company_name`, mêmes gardes), un helper partagé `normalize_company_ide(Option<&str>) -> Result<Option<String>, AppError>` **appelé aussi par l'assistant** (DRY : `onboarding.rs:560-567` cesse de porter sa copie du contrôle) ; `lib.rs` : la route dans `admin_routes`, à côté de `/name` ; commentaire de doc mis à jour : « il n'existe aucune route générique d'update company » (`companies.rs:128-132`) et les quatre mentions « les quatre routes recopient l'IDE » restent vraies. **Aucun repository changé** (`update_in_tx` suffit).
- **T3. Écran.** `features/settings/CompanyIdeSection.svelte`, `settings.api.ts` (`updateCompanyIde`), `settings.types.ts` (requête) ; `+page.svelte` : l'import et **une** balise à la place des lignes 920-925, rien d'autre. Conflit de version : relire par `fetchCompanyCurrent`, garder la saisie, mettre la version à jour, avis (même patron que `CurrencySettingsSection.svelte:174-188`). `formatIdeNumber` et `normalizeIdeForApi` réutilisés de `features/contacts/contact-helpers.ts` (DRY ; si l'import entre domaines gêne la lint, déplacer les deux fonctions vers `lib/shared/utils/` dans le même patch).
- **T4. Quatre locales** (`fr-CH`, `de-CH`, `it-CH`, `en-CH`), clés **neuves** : `settings-company-ide-add`, `settings-company-ide-none`, `settings-company-ide-saved`, `settings-company-ide-cleared`, `settings-company-ide-help`, `settings-company-ide-conflict`, `settings-company-ide-conflict-reload-failed` ; **réemployées** : `settings-field-ide` (IDE / UID / IDI / UID), `common-edit`, `common-save`, `common-cancel`. Sigle **selon la locale** (`IDE` fr, `UID` de et en, `IDI` it : `loader.rs:614`). `sitesTotal` de `i18n-keys.test.ts` recompté ; `lint-i18n-ownership` ; parité des quatre catalogues.
- **T5. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story. `docs/api-external.md` : **vérifié le 2026-12-08**, le guide ne documente pas `/companies/current/name` ni `/address` (écran web seulement) ; la nouvelle route suit : **aucune ligne à ajouter**, sauf si T0 trouve un renvoi (le dire).
- **T6. Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § *Corriger l'adresse et le nom de votre entreprise*, `:346-392`, label `sec:corriger-adresse-nom`) : le titre devient « …le nom et le numéro IDE de votre entreprise » ; **la ligne R122 (« Le numéro IDE ne se modifie pas ici », `:391`) est réécrite**, c'est une promesse qui devient fausse ; et, **chaque règle visible**, une phrase chacune :
  1. seul un administrateur ajoute, corrige ou efface l'IDE ; une clé d'API ne le peut pas ;
  2. même contrôle que l'assistant : le format `CHE-123.456.789` avec ou sans séparateurs, le suffixe `MWST`, `TVA` ou `IVA` toléré, **la clé de contrôle vérifiée** ; un numéro refusé reste à l'écran avec le message ;
  3. le champ **vidé** efface le numéro ; la ligne disparaît des documents produits ensuite ;
  4. ce que le changement fait aux documents (tableau ou liste) : **PDF figé : inchangé** (un administrateur peut le refiger) ; **facture validée jamais téléchargée ni envoyée, avoir, rappel : prennent le nouveau numéro** ; ni QR-facture, ni décompte de TVA, ni ordre de paiement, ni écriture ne portent l'IDE ;
  5. le journal d'audit garde l'ancien et le nouveau numéro ;
  6. un autre utilisateur qui a modifié la société entre-temps : le même avis que pour le nom (`sec:conflit-societe`, `:395`) ;
  7. **angle mort** (D4) : un numéro déjà porté par une autre société de l'installation est refusé par une erreur générique.
  Le chapitre *Onboarding* (`onboarding.tex`) et `premier-demarrage.tex:472` (manuel d'administration) disent que l'IDE est facultatif à l'assistant : **ajouter** « il se complète ensuite dans *Paramètres* ». Grep du symptôme avant la passe : `grep -rn "IDE" docs/manual/{fr,de,it,en}` ; PDF **aplatis** avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; **aucun PDF commité**. Les manuels DE/IT/EN ne sont pas touchés (traductions à venir) : le dire.
- **T7. Gates et recette visuelle.** Gate complet (Rust : `cargo fmt`, `build`, `clippy`, `test` ; frontend : `check`, `lint-i18n-ownership`, `test:unit`, `build`) sur idefix ; E2E : un spec neuf `frontend/tests/e2e/company-ide.spec.ts` (patron de `company-name.spec.ts` : ajout, correction, effacement, refus de clé fausse, lecture seule d'un Comptable) et rejeu de `company-name`, `company-address`, `company-contact-details`, `onboarding`. **Captures** (base de démonstration, thème clair, hors dépôt, `kesh-gate-logs/`), **avant et après** : *Paramètres → Organisation* (1) **avant** : société sans IDE, aucune ligne ; avec IDE, ligne sans bouton ; (2) **après** : sans IDE (« Non renseigné » + *Ajouter*), avec IDE (*Modifier*), en édition, refus de clé fausse, succès, vue Comptable ; (3) un **PDF de facture** avant/après la correction (ligne IDE présente, puis absente après effacement).
- **T8. Validation** et revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Société** ([#1959](https://github.com/guycorbaz/kesh/issues/1959)) : un administrateur ajoute, corrige ou efface le numéro IDE de la société dans *Paramètres → Organisation*, avec le contrôle de l'assistant (format et clé). Les factures dont le PDF est figé gardent leur numéro ; les documents produits ensuite (factures jamais ouvertes, avoirs, rappels) prennent le nouveau. Nouvelle route `PUT /api/v1/companies/current/ide`, écran web seulement.

*Aucune migration ; changement additif de l'API (route d'administration, fermée aux clés d'API).*

## Recoupements

Établis par `grep` dans les fichiers d'epic du dépôt le 2026-12-08, **sur `main` et l'epic 96 seulement** : les fichiers d'epic des Epics 81 à 83 (contributeur) et 91 **ne sont pas dans ce dépôt** (aucun `epic-81`, `epic-91` sous `_bmad-output/planning-artifacts/`) ; ce qu'on en sait vient d'autres fiches.

- **Epic 91 (91-1a, Paramètres en onglets)** : `epic-90-corrections-audit-interface.md:42` : la 91-1a **redécoupe les pages de Paramètres** (`settings/dunning` déplacée dans l'onglet *Rappels* ; `77-33-readme.md:83` : « change le menu latéral et les pages de Paramètres »). Elle touche `frontend/src/routes/(app)/settings/+page.svelte` **en entier** : fichier commun avec la 96-6.
- **Epics 81 à 83 (TVA, contributeur, PR attendue les 10 ou 11 décembre)** : leur liste de fichiers n'est pas au dépôt. Connus par ricochet : `provider_accept.rs`, `stripe.rs` et la page de revue des prestataires (`96-2…md:150`), `vat_report.rs`, `period.rs`, `journal_entries.rs` (`89-8…md:248`). **Rien ne dit qu'ils touchent `companies.rs`, `lib.rs` ou l'écran Paramètres**, mais un décompte de TVA a probablement un réglage de société (numéro de TVA = IDE + `MWST`) : **à demander à son agent avant le développement**.
- **Fichiers communs de la 96-6** : `frontend/src/routes/(app)/settings/+page.svelte` (91-1a, TVA éventuelle), `crates/kesh-api/src/lib.rs` (bloc `admin_routes` : tout epic qui ajoute une route), `crates/kesh-api/src/routes/companies.rs` (TVA éventuelle), `crates/kesh-api/tests/admin_pat_denied_e2e.rs` (liste de routes : un ajout par epic), quatre catalogues i18n (un bloc chacun), `sprint-status.yaml`, `facturation.tex` (Epic 77 : chapitre *Facturation* réécrit par tranches).
- **Le plus petit changement qui réduit le conflit** : (1) l'écran vit dans **un composant à part** (`CompanyIdeSection.svelte`), la page ne reçoit **qu'un import et une balise à la place d'un bloc de six lignes** : la 91-1a déplace la balise avec le reste de la section *Organisation*, sans résoudre de fusion textuelle ; (2) la route et son handler se posent **à côté de `/name`**, par un ajout pur (aucune ligne existante modifiée) ; (3) les clés i18n et la ligne de `admin_pat_denied_e2e.rs` sont des **blocs ajoutés en fin de section**, jamais intercalés. Si la 96-6 part **avant** la 91-1a, la 91-1a n'a qu'une balise à déplacer ; **après**, la 96-6 reprend la balise dans l'onglet *Organisation*. **Le second arrivé résout, dans sa branche, jamais dans `main`** ; aucun accord à demander à Guy.
- **Autres epics** : Epic 90 (95) : aucun fichier commun relevé ; Epic 96 (96-1 à 96-4) : aucun (frontend `payment-batches`, `provider`, `invoices`, `bank-accounts`).

## Angles morts assumés

- **Un PDF figé garde son IDE** (ancien, ou absent) jusqu'à un refigeage explicite : écrit au manuel, au texte d'aide, aux notes de version.
- **Avoirs et rappels déjà émis**, régénérés à chaque requête, **prennent le nouvel IDE** : comportement identique à celui du nom et de l'adresse (R119, R217), tracé à l'audit.
- **Deux sociétés, même IDE** : erreur générique `409` (D4) ; Kesh ne sert qu'une société par installation.
- **Le PDF imprime l'IDE normalisé** (`CHE109322551`), non `CHE-109.322.551` : fait existant, cosmétique, hors fiche (à tracer en issue P4 si Guy le souhaite).
- **Conflit de version à champ unique** : l'avis ne détaille pas, comme les quatre blocs voisins, la valeur « enregistrée entre-temps » ; il relit, garde la saisie et le dit (un seul champ, la valeur se lit à l'écran).
- **Données existantes** : un IDE déjà stocké dont la clé serait fausse (d'avant le contrôle de clé) est **refusé s'il est renvoyé tel quel** par ce formulaire ; l'administrateur le corrige ou l'efface. Aucune autre route ne le relit pour contrôle.

## Fichiers touchés (prévus)

Production : `crates/kesh-api/src/routes/companies.rs` (route, helper), `crates/kesh-api/src/routes/onboarding.rs` (appel du helper, DRY), `crates/kesh-api/src/lib.rs` (une route), `frontend/src/lib/features/settings/CompanyIdeSection.svelte` (neuf), `settings.api.ts`, `settings.types.ts`, `frontend/src/routes/(app)/settings/+page.svelte` (une balise), quatre `messages.ftl`. Tests : `kesh-api/tests/company_ide_e2e.rs` (neuf), `admin_pat_denied_e2e.rs`, `CompanyIdeSection.test.ts`, `settings-page.test.ts`, `i18n-keys.test.ts`, `frontend/tests/e2e/company-ide.spec.ts`. Manuel : `facturation.tex`, `onboarding.tex`, `premier-demarrage.tex`. **Modules de production : `kesh-api`, `kesh-i18n`, frontend `features/settings` : trois, sous la borne de cinq.** `kesh-db` n'est pas touché. **Aucune migration** : `ide_number` existe, `NULL`able, `UNIQUE` et `CHECK` déjà posés.

## Questions au Project Lead

- **Q1. L'effacement de l'IDE est-il permis ?** Recommandation : **oui** (même geste que l'assistant, champ vidé ; aucun total ne dépend de l'IDE ; l'audit garde l'ancienne valeur). L'alternative, un refus d'effacer, bloquerait qui a saisi un IDE qui n'est pas le sien.

## Change Log

- 2026-12-08 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted` : variante V (route dédiée + composant d'écran), Q1. Validation P1 à lancer : `96-6-validation-prompt-p1.md`.

## Dev Agent Record

*(vide)*
