# Story 96-8-cout-investi : le coût investi du rapport « Rendement par compte analytique » ne compte que les charges et les immobilisations

Status: done

*Fiche rédigée le 2026-12-08, remédiée après la validation P1 le même jour (agent de rédaction, Opus 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Branche de la fiche `story/96-8-cout-investi` ; la story se développera sur la même, après la validation. Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1981 (P2, `bug`)**. **Aucune migration, aucun changement de l'API : release `c`.** Modèle de forme : `96-4-comptes-bancaires-relecture-perimee.md`. Le correctif change un **calcul** (décision de Guy du 2026-12-08, rapportée par l'issue) ; le **choix de la règle de reconnaissance** d'une immobilisation est un choix technique de l'orchestrateur, soumis à Guy en Q1 sans bloquer.*

## Story

En tant qu'utilisateur qui suit un immeuble ou un projet par un compte analytique, je veux que le **coût investi** du rapport « Rendement par compte analytique » ne compte que mes **charges** et mes **immobilisations**, pour que le rendement ne baisse pas parce qu'une facture client n'est pas encore payée ou parce que la TVA récupérable s'accumule.

## Le comportement actuel

`generate_project_return` (`crates/kesh-report/src/project_report.rs`, SQL de la ligne 457-459) additionne, par compte analytique, `débit − crédit` des lignes dont le compte est :

- de type `Expense` ; **ou**
- de type `Asset` **dont le numéro ne commence pas par `10`** (`a.number NOT LIKE '10%'`).

Tout le reste de l'actif est donc compté : débiteurs (1100), ducroire (1109), impôt anticipé (1170), **TVA récupérable (1171)**, stock (1200), transitoires (1300), titres (1400) et les vraies immobilisations. Les comptes `10xx` (caisse, poste, banque, 1040 avoirs à court terme) sont exclus.

Le tag d'un compte analytique se propage à **toutes les lignes** d'une écriture de facture (client, fournisseur, règlement). Une facture client validée et non payée laisse donc sa créance (1100, débit) dans le coût ; la TVA d'un achat laisse 1171 dans le coût après le paiement.

**Origine.** Décision DC8 de Guy du 2026-07-04 (`19-6-rapports-analytiques.md:45`) : « **DC8 — Coût investi exclut la trésorerie** [FIGÉ — Guy 2026-07-04] : le « Coût investi » du Rendement = Σ lignes `Expense` + Σ lignes `Asset` **dont le numéro de compte ne commence PAS par `10`** (exclut banque/caisse classe 10xx). Rationale : la ligne banque d'un règlement, taguée par propagation document-level (19-3/19-4/19-5), ne doit pas gonfler le coût investi ; seuls les vrais comptes d'immobilisation/actif d'investissement (14xx/15xx…) comptent. SQL : `(a.account_type = 'Expense') OR (a.account_type = 'Asset' AND a.number NOT LIKE '10%')`. Testé (AC16c + piège 4). » La formule écrite n'a exclu que `10%` ; l'intention n'a jamais été tenue. **Test qui fige l'écart** : `return_excludes_treasury_and_computes_rendement` (`crates/kesh-report/tests/project_return.rs:107`) compte la banque 1100 « Asset non-10xx → COMPTE dans coût » (l. 141) et attend 450 (l. 188-193).

**Effet.** Le coût est le plus souvent trop élevé (créance non payée, TVA récupérable) et le rendement trop bas ; mais le coût est trop **bas** dans un exercice où s'encaisse une facture d'un exercice antérieur : le règlement (D 1020 / C 1100) porte le compte analytique de la facture (`crates/kesh-api/src/routes/reconciliation.rs:3235`, `crates/kesh-db/src/repositories/grouped_settlements.rs:820`) et le crédit de 1100 vient en déduction. Exemple : en 2027, une charge de 5 000 et l'encaissement de 1 080 d'une facture de 2026 ; `main` donne **3 920**, le correctif **5 000**. À l'écran, en PDF et en CSV (même `ProjectReturnReport`). **Aucun effet sur les écritures, les soldes, le résultat net ni les revenus.**

## Comment reconnaître une immobilisation : les voies comparées

Établi au code, par lecture :

- **Aucun rôle d'immobilisation.** `AccountRole` (`kesh-db/src/entities/account.rs:90`) compte dix rôles : créance, produit par défaut, dette, TVA récupérable, TVA due, décompte, quatre rôles de fonds propres. Aucun ne désigne une immobilisation.
- **Le bilan ne tient aucune règle « immobilisé / circulant »** : `balance_sheet.rs` ne contient ni « immobil » ni « circulant » (relevé par grep) ; seuls les groupes optionnels de l'arbre du plan (`groupes.rs`, `parent_id`) les séparent à l'affichage.
- **Les trois plans livrés** (`crates/kesh-core/assets/charts/{pme,independant,association}.json`) portent tous un groupe **`14` « Actifs immobilisés »** (type `Asset`, parent `1`), sous lequel sont les comptes `14xx` à `16xx` : titres 1400 (PME seulement), machines 1500, mobilier 1510, informatique 1520, immeubles 1600 (PME), véhicule 1600 (indépendant), et leurs **amortissements cumulés 1509, 1519, 1529** (les trois plans) et **1609** (plan indépendant seulement) (type `Asset`, solde créditeur). Le groupe `10` « Actifs circulants » porte tout le reste de l'actif (1000 à 1300). Les trois plans n'ont aucun numéro 17, 18 ou 19.
- **Le numéro d'un compte est libre** (texte, 10 caractères au plus : `routes/accounts.rs:119`), donc un compte créé ou importé peut porter n'importe quel numéro, avec un point (1040.1, miroirs).

| Voie | Ce qu'elle fait | Défaut |
|---|---|---|
| **A. Numéro de `14` à `18` (retenue)** : `a.number REGEXP '^1[4-8]'` pour un compte `Asset` | Compte les immobilisations du plan suisse (groupes 14 à 18 : immobilisations financières, corporelles, incorporelles ; le 18 est gardé pour le capital non versé et les charges activées que des plans plus anciens y rangent). Juste pour les trois plans livrés. Un seul prédicat SQL change. | Un compte `Asset` créé hors de ces numéros (par exemple un « Immeuble » numéroté 1300 ou 0100) n'est pas compté. |
| B. Descendants du groupe `14` dans l'arbre (`parent_id`) | Suit le plan même renuméroté ; `ArbreComptes` existe (`groupes.rs`). | Deux requêtes ou un CTE récursif ; un compte créé sans parent `14` est exclu comme en A ; plus lourd pour un gain qu'aucun des trois plans n'établit. |
| C. Un rôle ou un indicateur « immobilisation » par compte | Le plus fidèle : l'utilisateur désigne. | **Migration** (colonne, rattrapage des comptes existants, registre `POST_RESTORE_BACKFILLS`, bump, audit d'idempotence), écran du plan, quatre locales : sort du périmètre d'un P2 de formule, release `b`. |
| D. Exclure des rôles (créance, TVA récupérable) et `10` | Aucune règle de numéro. | Laisse 1109, 1170, 1200, 1300 et tout actif circulant créé par l'utilisateur : le défaut resterait. |

**Voie retenue : A.** Elle est la plus simple qui soit juste pour les trois plans livrés, sans migration. Le bilan et DC1 disent « jamais le numéro » pour la **nature** d'une ligne ; DC8 a déjà décidé, pour le coût investi, de lire le numéro (`NOT LIKE '10%'`) : la voie A garde ce principe et le resserre. `REGEXP` fonctionne sur MariaDB et sur le texte des numéros à point (`1450.1` compte, `1.5` non).

### Ce que la voie A fait des cas particuliers

- **Compte personnalisé** : `Asset` numéroté de `14` à `18` (`1450`, `1850.1`) : compté. `Asset` numéroté ailleurs (`1300`, `0100`, `A1`, `19xx`) : **non compté** ; avant, il l'était (hors `10`). Angle mort assumé, écrit au manuel, Q1.
- **Plan importé** : même règle, par le numéro ; un plan qui range ses immobilisations ailleurs que de 14 à 18 n'est pas reconnu (même angle mort).
- **Amortissements cumulés (1509, 1519, 1529, 1609 : soldes créditeurs)** : ils sont dans `14`, donc comptés **avec leur signe** (`débit − crédit`, négatif). Pour une écriture d'amortissement dont les **deux lignes** portent le compte analytique (D charge 6800 / C 1509), la charge (+) et la correction (−) **s'annulent** : pas de double compte. Si **seule** la charge est taguée, elle compte en plus de l'immobilisation (double compte apparent) ; si **seul** le 1509 l'est, le coût baisse. **Comportement identique à l'actuel** (1509 est `Asset` hors `10`) : la story ne le change pas. Cas qui ne fausse ni les comptes ni les données : **écrit au manuel, non codé** (règle du 2026-12-04).
- **Règlement d'une facture d'un exercice antérieur** : D 1020 / C 1100, les deux lignes taguées. Avant, le crédit de 1100 (négatif) réduisait le coût de l'exercice de l'encaissement ; après, 1100 n'est plus compté et le coût est inchangé (AC 1 bis). Le coût d'un exercice **monte** donc par rapport à `main` dans ce cas.
- **Compte de type `Liability` numéroté de 14 à 18** : jamais compté (la règle exige le type `Asset`), avant comme après.
- **Un coût total négatif ou nul** : rendement « — » (garde `cout_investi > 0`), inchangé.
- **Section omise** : le rapport omet une section dont coût, revenus et charges sont nuls (`project_report.rs:496-498`). Après le correctif, un compte analytique dont le seul mouvement est une créance ou une TVA récupérable disparaît du rapport.
- **Acompte** : Kesh n'a pas de modèle d'acompte (`reconciliation.rs:292`). Un acompte versé à un fournisseur, posé sur un compte de classe 11 ou 13, **cesse d'être compté** (il l'était) ; posé sur un compte `15xx` (immobilisation en cours), il est compté. Un acompte reçu d'un client est une dette (type `Liability`) : jamais compté, avant comme après.
- **Trésorerie 1000 à 1040** : exclue avant, exclue après (aucun numéro de `14` à `18`).

## Exemple chiffré

Compte analytique « Immeuble », exercice 2026, trois écritures **entièrement taguées** (propagation du document) :

1. Facture client **non payée** 1 080 : D 1100 `Débiteurs` 1 080 / C 3000 `Revenus` 1 000 / C 2200 `TVA due` 80.
2. Facture fournisseur de travaux : D 4000 `Charges` 5 000 / D 1171 `Impôt préalable` 385 / C 2000 `Créanciers` 5 385.
3. Achat d'une machine : D 1500 `Machines` 20 000 / C 1020 `Banque` 20 000.

| | Avant | Après |
|---|---|---|
| Coût investi | 5 000 + **1 080** (1100) + **385** (1171) + 20 000 = **26 465** | 5 000 + 20 000 = **25 000** |
| Revenus | 1 000 | 1 000 |
| Résultat net (revenus − charges) | −4 000 | −4 000 |
| Rendement | 1 000 / 26 465 = **3,78 %** | 1 000 / 25 000 = **4,00 %** |

Amortissement de 800 sur la machine, D 6800 / C 1509, les deux lignes taguées : avant et après, coût **inchangé** (+800 − 800) ; seule la ligne 6800 taguée : coût **27 265** avant (26 465 + 800), **25 800** après (25 000 + 800) ; seule la ligne 1509 taguée : **25 665** avant (26 465 − 800), **24 200** après (25 000 − 800).

Règlement en 2027 d'une facture de 2026 (D 1020 `Banque` 1 080 / C 1100 `Débiteurs` 1 080, les deux lignes taguées) avec une charge de 5 000 la même année : `main` **3 920**, après **5 000**.

## Critères d'acceptation

1. **Une créance n'entre pas dans le coût.** Facture client validée et non payée, taguée : D 1100 1 080 : `cout_investi` n'augmente pas. Rouge sur `main`.
1 bis. **Le règlement d'une facture d'un exercice antérieur ne réduit pas le coût.** Une charge de 5 000, et D 1020 1 080 / C 1100 1 080 les deux lignes taguées, dans le même exercice : `cout_investi` = 5 000 (sur `main` : 3 920). Rouge sur `main`.
2. **La TVA récupérable n'entre pas.** D 1171 385 taguée : coût inchangé. Rouge sur `main`.
3. **Les autres actifs circulants n'entrent pas** : 1109, 1170, 1200, 1300 (un test par compte ou un test à plusieurs lignes aux montants distincts, de sorte qu'aucun ne puisse masquer un autre). Rouge sur `main`.
4. **Les immobilisations entrent, aux bornes** : `1400`, `1500`, `1600`, un compte créé `1450`, `1850`, `1800.1` comptent ; `1399`, `1300`, `1900`, `1999`, `1` et `10` (groupes) et un compte à numéro non numérique ne comptent pas. **Un compte de type `Liability` numéroté de 14 à 18 (par exemple `1450`) ne compte pas.** Un montant distinct par compte.
5. **Les charges entrent** (inchangé) et **la trésorerie 10xx n'entre pas** (inchangé).
6. **Amortissement** : D 6800 800 / C 1509 800, deux lignes taguées : coût inchangé ; seule la ligne 6800 taguée : coût + 800 ; seule la ligne 1509 taguée : coût − 800 (comportement figé par test, non modifié).
7. **Le test existant** `return_excludes_treasury_and_computes_rendement` est **réécrit** : 100 (charge) + 300 (1500) = **400** ; la banque 1100 (50) et la trésorerie 1020 (999) ne comptent pas ; rendement `200 / 400 × 100` = **50,00** (au lieu de 450 et 44,44). La ligne `// Banque 11xx … COMPTE dans coût` et son message d'assertion sont corrigés.
8. **Les autres tests** de `project_return.rs` (rendement nul, rollup 160, cumulé 140, scope vide) et `project_reports_e2e.rs` (`coutInvesti` `120.0000`) sont verts **sans modification d'assertion**. Relus et jugés non touchés : `crates/kesh-report/tests/rapports_chf_seulement.rs:206` (le 91 est un revenu, la banque n'est pas taguée) et `crates/kesh-api/tests/project_reassignment_e2e.rs:891-914` (comparaison de P et de Q avant et après, relative ; le montage de la facture réglée y pose des lignes 1100 et 1020 taguées) : verts sans modification, à confirmer au gate.
9. **Sections et totaux cohérents** : une section dont le seul mouvement est une créance (coût, revenus et charges nuls après le correctif) est omise ; le total est la somme des sections ; le rendement du total se calcule sur les totaux.
10. **Écran, PDF et CSV** rendent le montant du rapport sans autre changement (même `ProjectReturnReport`) : un test de l'API (`project_reports_e2e.rs`) lit `coutInvesti` d'un compte analytique portant une charge **et** une créance : la créance n'y est pas.
11. **Mutations** (§ T2) : chacune fait rougir au moins un test.
12. **Manuel** : § T4. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- **T0. Reprise.** Rebaser `story/96-8-cout-investi` sur l'epic. Recoupements : voir § *Recoupements*.
- **T1. Tests rouges** (`crates/kesh-report/tests/project_return.rs`, motif des helpers `mk_account`, `post`, `mk_project` du fichier) : AC 1, 1 bis, 2 à 4, 6, 7, 9 ; AC 10 dans `crates/kesh-api/tests/project_reports_e2e.rs`. AC 1, 1 bis, 2 à 4 et 7 rouges sur `main`.
- **T2. Correctif.** Un prédicat dans `generate_project_return` : `a.account_type = 'Expense' OR (a.account_type = 'Asset' AND a.number REGEXP '^1[4-8]')`. Réécrire les doc-comments (`ProjectReturnSection.cout_investi`, `generate_project_return`, l. 392 et 443-444) et l'en-tête de `project_return.rs` : « Expense + Asset d'immobilisation (14 à 18) ». **Mutations** (chacune rejouée, journal dans `kesh-gate-logs/`) : M1 remettre `NOT LIKE '10%'` ; M2 `[4-8]` → `[3-8]` ; M3 `[4-8]` → `[4-9]` ; M4 `[4-8]` → `[5-8]` ; M5 retirer la branche `Expense` ; M6 retirer le préfixe `^` ; M7 `[4-8]` → `[4-7]` (tuée par le compte `1850` de l'AC 4) ; M8 retirer `a.account_type = 'Asset' AND` (tuée par le compte `Liability` numéroté 14 à 18 de l'AC 4, non compté). Chacune rougit au moins un test nommé ; après chaque mutation défaite, `touch` du fichier (binaire périmé).
- **T3. Propagation (grep du symptôme).** Greper sur tout le dépôt `NOT LIKE '10%'`, `hors 10`, `10xx`, `trésorerie` près de « coût investi », `DC8`, `cout_investi`, `coutInvesti`, « actifs immobilisés » : code, doc-comments, tests, fiches **en cours** (`19-6`, `19-6b` sont de l'historique : ne pas réécrire, annoter au Change Log), quatre locales (`reports-project-return-*`), fallbacks Svelte, manuels (**PDF aplatis** avant de greper), `website/`, `README.md`, brochure et fiche technique. Résultat attendu connu : seul le manuel FR en parle (`comptabilite-analytique.tex`) ; le manuel DE, IT et EN, la brochure et le site : à vérifier, non supposés.
- **T4. Manuel** (`docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`) : voir § *Manuel*.
- **T5. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story.
- **T6. Gates.** Gate ciblé en cours de boucle : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(project_return) | binary(project_reports_e2e) | binary(rapports_chf_seulement) | binary(project_reassignment_e2e)'`. **Gate complet** au push et avant `done` ; E2E complet : aucun écran modifié, mais la règle exige l'E2E complet au dernier commit de code. Manuel modifié : `cargo test -p kesh-api --test textes_coherents`. **Recette visuelle** : aucun contrôle visible n'est modifié (même tableau, mêmes colonnes) ; une capture de l'écran sur la base de démonstration, **avant et après**, avec l'exemple chiffré, est jointe au Dev Agent Record (thème clair, hors dépôt, `kesh-gate-logs/`). Pas de gate frontend (aucun fichier touché).
- **T7. Validation** et revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Manuel

Règle **R045** du chapitre *Comptabilité analytique*, en cours de réécriture dans la branche `story/77-13-analytique-exports` (lue le 2026-12-08). Elle y est écrite, dans **une puce seule** (décision D5 de la 77-13, faite pour cela) :

> *Coût investi* additionne les comptes de charge et les comptes d'actif dont le numéro ne commence pas par 10, débit moins crédit. Les créances clients et la TVA récupérable en font partie. `% R045`

**Phrase neuve** (même puce, même marqueur) :

> *Coût investi* additionne les comptes de charge et les comptes d'immobilisation, c'est-à-dire les comptes d'actif dont le numéro commence par 14, 15, 16, 17 ou 18, débit moins crédit. Les créances clients, la TVA récupérable, la trésorerie et les autres actifs circulants n'en font pas partie. `% R045`

**Deux phrases d'angle mort** à la suite, en puces séparées (règle du 2026-12-04, cas rares écrits et non codés) : (a) *Un compte d'actif que vous créez vous-même n'est compté comme immobilisation que si son numéro commence par 14 à 18.* (b) *Les amortissements cumulés (par exemple 1509) sont des comptes d'immobilisation : portez le compte analytique sur les deux lignes de l'écriture d'amortissement, la charge et l'amortissement cumulé ; l'amortissement ne change alors pas le coût investi.* **Règle R048** (le rapport « omet un compte analytique sans mouvement ») : devient *« omet un compte analytique sans charge, produit ni immobilisation »* et ajoute : *« S'il n'en reste aucun, l'écran dit « Aucun mouvement tagué… », même si une créance ou de la TVA récupérable y est taguée. »*, car le correctif fait disparaître un compte dont le seul mouvement est une créance ou une TVA récupérable (`project_report.rs:496-498`). **Texte d'écran** « Aucun mouvement tagué sur ce compte analytique pour la période. » (`reports-project-return-empty`, quatre locales, `pdf.rs:2259`, `ProjectReturnView.svelte:30`) : reste vrai de tout compte sans écriture taguée, et inexact seulement pour un compte dont tous les mouvements sont des créances ou de la TVA récupérable ; changer ce texte touche quatre catalogues, le PDF et un fallback Svelte pour un cas qui ne fausse ni les comptes ni les données : **angle mort assumé**, écrit au manuel par la nouvelle formulation de R048, sans changement de code.

**Ce que le second arrivé change.** La 77-13 est terminée (branche `story/77-13-analytique-exports`, PR #1983 vers `main` en cours) : **la 96-8 est la seconde arrivée**. Elle reprend `main` une fois la 77-13 entrée, puis, dans `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` :

- remplace la puce `% R045` par la phrase neuve et ajoute les deux puces d'angle mort ; réécrit la ligne `% R048` comme ci-dessus ; constat au 2026-12-08 : la 77-13 ne porte plus l'ancien paragraphe (« charges + actifs immobilisés ; la trésorerie… exclue »), il n'y a rien à y réécrire ;
- corrige, par une annotation datée et non une réécriture, la **ligne R045 de l'inventaire** de la fiche `77-13-analytique-exports.md` (l. 247) et l'entrée OA33 (l. 125), qui décrivent la formule fausse, et retire la réserve « Q1 » du coût investi si elle y figure (la formule est tranchée) ;
- n'a rien à résoudre dans le TeX tant que la 77-13 n'est pas dans `main` : le correctif de code et ses tests ne dépendent pas d'elle, seul le manuel attend.
- Un seul marqueur `R045`, une seule puce (D5 de la 77-13).
- **Manuels DE, IT et EN** : les traductions viendront plus tard ; à vérifier au grep si un chapitre analytique existe déjà dans l'une des langues.
- `docs/api-external.md` ne documente pas ce rapport (relevé : aucune occurrence de `project-return` ni de `coutInvesti`) : rien à y écrire ; le serveur MCP ne l'expose pas (relevé : `rendement_projet` n'est appelé que par `routes/reports.rs`).

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Rendement par compte analytique** ([#1981](https://github.com/guycorbaz/kesh/issues/1981)) : le coût investi ne compte plus que les charges et les immobilisations (comptes de 14 à 18). Les créances clients, la TVA récupérable et les autres actifs circulants en sont sortis : le coût baisse le plus souvent et le rendement monte. Dans un exercice où vous encaissez une facture d'un exercice antérieur, le coût monte au contraire, car l'encaissement ne le diminue plus. Les écritures, les soldes, les revenus et le résultat net ne changent pas. Un compte d'actif créé par vos soins n'est compté que si son numéro commence par 14 à 18.

*Aucune migration ; aucun changement de l'API (le champ `coutInvesti` garde son nom et son type, sa valeur change).* Une intégration qui lit `coutInvesti` voit des valeurs différentes, le plus souvent plus basses : à dire en une phrase aux notes, sans ⚠️ (le contrat documenté n'en parle pas).

## Recoupements

- **Epic 92** (rapports multi-exercices, `epic/92-rapports-multi-exercices`, non entré dans `main`) : relevé le 2026-12-08, `git log main..origin/epic/92-rapports-multi-exercices -- crates/kesh-report/src/project_report.rs crates/kesh-report/tests/project_return.rs` est **vide** : l'epic n'a aucun commit sur ces fichiers. **La 96-8 n'attend pas** ; la 92-4 reprendra le prédicat (`REGEXP '^1[4-8]'`) en reprenant `main`. Même relevé, vide, sur `epic/91-nettoyage-menu-parametres` et `epic/98-socle-interface` (branches locales et distantes lues).
- **Epic 69** (amortissements, #408 ; aucun fichier dans `main`, aucune branche locale ni distante relevée le 2026-12-08) : un registre qui engendrerait des écritures d'amortissement devra **tagger les deux lignes** (charge et 1509) pour que le coût investi reste neutre. À dire à son kickoff.
- **Epic 98** (socle de l'interface) et **Epic 91** (menus) : aucun fichier commun relevé, par `git diff --name-only main...<branche>` sur `epic/98-socle-interface`, `epic/91-nettoyage-menu-parametres` et les stories 98-1 et 98-2 (ni `project_report.rs`, ni le manuel analytique, ni `messages.ftl`, ni `pdf.rs`) (`ProjectReturnView.svelte`, `reports.types.ts` ne sont pas touchés ici).
- **Epic 77, story 77-13** : voir § *Manuel*.
- **TVA du contributeur (Epics 81 à 88)** : sa liste de fichiers ne nomme pas `project_report.rs` (relevé dans le fichier d'epic 96 ; **à refaire sur ses branches poussées**). La règle ne dépend pas du rôle `VatRecoverable` : un changement de rôles de TVA ne la touche pas.

## Décisions et questions

- **D1 (orchestrateur, choix technique)** : voie A, numéros de 14 à 18. Aucune migration.
- **D2** : l'étiquette **P2** de l'issue est gardée.
- **Q1 à Guy** (ne bloque pas le développement ; Guy n'a pas encore répondu : la **recommandation est retenue par défaut**, soit la voie A, numéro de 14 à 18, écrite au manuel) : *« Un compte d'actif que vous créez vous-même compte comme immobilisation seulement si son numéro commence par 14 à 18 ; est-ce suffisant, ou voulez-vous pouvoir désigner chaque immobilisation à la main (plus lourd, avec une migration) ? Je recommande de s'en tenir au numéro et de l'écrire au manuel. »*

## Hors périmètre (signalé)

- **#1442** (arrondi du rendement) : aucune autre formule ne change ; `rendement_pct` et son `round_dp(2)` sont intacts. Reste à part.
- **Les revenus** (`Revenue`, `crédit − débit`) et le résultat net : inchangés.
- Aucun PDF, aucun CSV, aucune locale ne change (mêmes libellés). Le texte d'écran « Aucun mouvement tagué… » reste (§ *Manuel*, angle mort assumé).

## Angles morts assumés

- Un actif immobilisé créé hors de 14 à 18 n'est pas compté (Q1) ; avant, il l'était.
- La charge d'amortissement et sa correction ne s'annulent que si les deux lignes sont taguées (écrit au manuel).
- Un compte analytique dont le seul mouvement est une créance ou de la TVA récupérable disparaît du rapport sans que l'écran dise pourquoi (R048 réécrite au manuel).
- Les rapports déjà **exportés** (PDF, CSV) gardent l'ancien coût : un export ne se recalcule pas.

## Règle de splitting préventif

Un module de production : `kesh-report` (`project_report.rs`) ; tests dans `kesh-report` et `kesh-api` ; manuel. Bien sous la borne de cinq. Une issue, un comportement. **Pas de dérogation.**

## Fichiers touchés (prévus)

Production : `crates/kesh-report/src/project_report.rs` (un prédicat, doc-comments). Tests : `crates/kesh-report/tests/project_return.rs`, `crates/kesh-api/tests/project_reports_e2e.rs`. Manuel : `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`. **Aucun catalogue i18n, aucun fichier frontend, aucune migration.**

## Dev Agent Record

*Développement du 2026-12-08 (agent de développement, Opus 5.5). Tête de départ `e0df33e52` ; commits : fiche prête, tests rouges, prédicat.*

- **Tests rouges d'abord** (`project_return.rs`, 12 tests au total) : sur le code de `main`, **7 rouges** sur 12 (`return_excludes_receivable`, `return_settlement_does_not_reduce_cost` : 3 920 au lieu de 5 000, `return_excludes_recoverable_vat`, `return_excludes_other_current_assets`, `return_counts_fixed_assets_at_boundaries`, `return_omits_section_with_only_receivable`, et le test réécrit `return_excludes_treasury_and_computes_rendement` : 450 au lieu de 400). Verts avant et après : amortissement (`return_depreciation_tag_combinations`, comportement figé : 20 000 / 20 800 / 19 200 avec 800 d'amortissement), rendement nul, rollup, cumulé, scope vide. AC 10 : `project_return_cost_excludes_receivable` dans `project_reports_e2e.rs` (charge 120 et créance 1 080 taguées : `coutInvesti` = 120.0000).
- **Prédicat** : `a.account_type = 'Expense' OR (a.account_type = 'Asset' AND a.number REGEXP '^1[4-8]')` ; doc-comments réécrits (`cout_investi`, `generate_project_return`). Aucune autre formule ne change. Un test existant réécrit : 400 et rendement 50,00 (AC 7).
- **Mutations** (journal `kesh-gate-logs/s96-8/mutations.log`, une à la fois, source restaurée par `git checkout` puis `touch`, `git status` propre après chacune et à la fin) : M1 (`NOT LIKE '10%'`) 7 rouges ; M2 (`[3-8]`) 2 rouges (`return_counts_fixed_assets_at_boundaries`, `return_excludes_other_current_assets`) ; M3 (`[4-9]`) et M4 (`[5-8]`) : `return_counts_fixed_assets_at_boundaries` ; M5 (sans la branche `Expense`) 9 rouges ; M6 (sans `^`) 2 rouges (`return_excludes_other_current_assets`, `return_excludes_recoverable_vat`) ; M7 (`[4-7]`) : `return_counts_fixed_assets_at_boundaries` (compte 1850) ; M8 (sans `account_type = 'Asset'`) : `return_counts_fixed_assets_at_boundaries` (compte `Liability` 1460). Huit mutations sur huit tuées. Première tentative de M2 à M7 refusée par le script (motif non unique, aucune écriture), relancée avec un motif unique.
- **Contrôles** : `cargo fmt --all -- --check` propre ; `cargo clippy --workspace --all-targets -- -D warnings` sans avertissement ; `cargo nextest run -E 'binary(project_return) | binary(project_reports_e2e) | binary(rapports_chf_seulement) | binary(project_reassignment_e2e)'` : **58 tests, 58 verts** (avant mutations) ; `project_return` rejoué après la dernière restauration : 12 sur 12. Ni gate complet ni E2E complet (l'orchestrateur). Bases : `#[sqlx::test]` (bases éphémères), aucune base partagée touchée. Aucun fichier frontend touché : ni `npm run check`, ni test frontend.
- **Propagation (T3)** : grep du symptôme sur `crates`, `docs/manual/fr`, `frontend/src`, `website`, `README.md`, `docs/api-external.md`, locales : seul le manuel FR (`comptabilite-analytique.tex`, l. 90 de cette branche) décrit la formule ; `docs/manual/{de,it,en}`, `website/` : aucune occurrence de « coût investi ». Brochure et fiche technique, PDF des manuels non aplatis : non relevés par l'agent (à vérifier à la revue).
- **Manuel (T4) : en attente jusqu'au 2026-12-08, voir l'entrée suivante.** Au `git fetch` du 2026-12-08, la PR #1983 (77-13) est encore **ouverte** ; le chapitre neuf n'est pas dans `origin/main`. Rien n'est écrit dans l'ancien chapitre. Restent à faire une fois #1983 fusionnée : fusionner `origin/main`, réécrire la puce `% R045`, ajouter les deux puces d'angle mort, réécrire `% R048` (avec la phrase sur l'écran « Aucun mouvement tagué… ») et le conseil d'amortissement ; `scripts/langage-clair.py` ; `cargo test -p kesh-api --test textes_coherents` ; annotations datées de `77-13-analytique-exports.md` (l. 125 et 247).
- **Recette visuelle** : aucun contrôle visible modifié ; capture avant/après non prise par l'agent (à la charge de l'orchestrateur si elle est voulue).

## Change Log

- 2026-12-08 — Fiche rédigée (agent de rédaction, Opus 5.5), statut `drafted` ; voie A retenue ; Q1 posée à Guy. Les fiches `19-6` et `19-6b` (DC8) restent telles quelles : historique, la formule d'alors n'a jamais tenu son motif.
- 2026-12-08 — **Validation P1** (Opus, tête `e0805dc6a`, 0 CRITICAL / 0 HIGH / 1 MEDIUM / 6 LOW) et **remédiation** (agent de rédaction, relues au code) : M1 le sens de l'effet était faux, le coût monte dans un exercice où s'encaisse une facture d'un exercice antérieur (`reconciliation.rs:3235`, `grouped_settlements.rs:820`) : § *Le comportement actuel*, § *Exemple chiffré*, notes de version et AC 1 bis corrigés ; L1 amortissement chiffré (seule 6800 : 27 265 avant, 25 800 après ; seule 1509 : 25 665 et 24 200) ; L2 R048 réécrite, texte d'écran déclaré angle mort assumé ; L3 groupe 18 motivé ; L4 mutations M7 et M8 et AC qui les tuent (compte `Liability` numéroté 14 à 18) ; L5 1609 propre au plan indépendant, DC8 citée entière depuis `19-6-rapports-analytiques.md:45`, AC 8 et gate ciblé étendus à `rapports_chf_seulement.rs:206` et `project_reassignment_e2e.rs:891-914` (relus : non touchés) ; L6 l'Epic 92 n'a aucun commit sur ces fichiers (`git log main..origin/epic/92-… --` vide), la 96-8 n'attend pas. La 77-13 étant terminée (PR #1983), la 96-8 est la seconde arrivée : § *Manuel* ne décrit plus que ce cas, avec le conseil sur l'amortissement. Recoupements des Epics 69, 91 et 98 relus. Prochaine passe : P2 ciblée (Haiku), prompt `96-8-validation-prompt-p2-ciblee.md`.
- 2026-12-08 — **Validation P2 ciblée** (Haiku, tête `e0df33e52`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, validation terminée. LOW corrigés : l. 118 (la 77-13 ne porte plus l'ancien paragraphe : constat au lieu de condition) ; R048 complétée de la phrase sur l'écran « Aucun mouvement tagué… ». Q1 : sans réponse de Guy, la recommandation (voie A) est retenue par défaut. Statut `ready-for-dev`.
- 2026-12-08 — **Développement** (agent de développement, Opus 5.5) : tests rouges (7 rouges sur 12 à `project_return`), prédicat `REGEXP '^1[4-8]'`, mutations M1 à M8 toutes tuées, 58 tests ciblés verts, fmt et clippy propres ; manuel en attente de la PR #1983 ; statut `review`. Prochaine passe : revue de code P1 complète (Opus), prompt `96-8-review-prompt-p1.md`.
- 2026-12-08 — **Revue P1** (Opus, tête `46e25ce20`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 4 LOW, de texte, corrigés : conseil d'amortissement (en vue *Exercice*, l'achat d'un exercice passé n'est pas dans le coût) ; effet sur `coutInvesti` ; commentaire de la section omise (`project_report.rs`) ; statut au fichier d'epic. La partie manuel, écrite après l'entrée de la PR #1983, aura sa passe ciblée.
- 2026-12-08 — **Manuel (T4)** (agent de rédaction, Opus 5.5) : `main` repris (PR #1983 entrée, fusion `bc68946a6`, sans conflit). `comptabilite-analytique.tex` : R045 réécrite (charges et immobilisations, une immobilisation étant un compte d'actif de 14 à 18 ; créances, TVA récupérable, trésorerie et autres actifs circulants exclus), deux puces d'angle mort (compte d'actif créé par l'utilisateur ; amortissement cumulé, avec le conseil de tagger les deux lignes), R048 réécrite (« sans charge, produit ni immobilisation », « y compris quand des montants s'y annulent », écran « Aucun mouvement tagué… » même si une créance ou de la TVA récupérable y est taguée), chacune relue contre `project_report.rs` (prédicat `REGEXP '^1[4-8]'`, section omise quand coût, revenus et charges sont nuls). Annotations datées de `77-13-analytique-exports.md` (OA33 l. 125, R045 l. 247 ; la réserve Q1 y était tranchée). Contrôles : `langage-clair.py mesure` (chapitre `sec:analytique-rendement` : plus longue phrase 24 mots, aucun dépassement) et `glossaire` (0 terme à éviter) ; compilation du manuel utilisateur hors dépôt (`kesh-gate-logs/s96-8/pdf/`, 3 passes, 263 pages), rendu relu en texte aplati ; `textes_coherents` : 44 tests sur 44 verts. Aucun PDF versionné touché. Capture avant/après (T6) : aucun contrôle visible modifié ; elle suppose une base de démonstration et un backend, non montés ici : **déclarée à l'orchestrateur**. Prochaine passe : P2 ciblée (Sonnet, lentille manuel contre code), prompt `96-8-review-prompt-p2-ciblee.md`.
- 2026-12-08 — **Revue P2 ciblée** (Sonnet, manuel contre code, tête `bf8706b25`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 1 LOW, de texte, corrigé : la section du rendement dit maintenant que la vue *Exercice* ne compte que les opérations de l'exercice. Capture avant/après de T6 retirée : aucun contrôle visible ne change. Boucle terminée ; gate complet et E2E complet à suivre.
- 2026-12-09 — **Terminée.** Gate commun aux 96-7 à 96-11, sur `story/96-lot-commun`. Rust et frontend à la tête `1a7b09ffb`, sur la station : 7520 tests Rust passés, 0 échec, 24 ignorés (306 groupes) ; 7097 tests Vitest, `check`, `lint-i18n-ownership` et `build` verts. E2E complet sur le serveur d'exécution à `714892519` : 660 passés, 22 ignorés ; échecs : les sept de la KF-029 et `supplier-documents.spec.ts:183` (délai de 5 s dépassé sous charge, fichier rejoué trois fois, 30 tests sur 30 verts). Entre les deux têtes, une seule ligne de production change (`crates/kesh-api/src/exports/mod.rs`, une republication inutilisée retirée) ; l'E2E ne s'est pas rejoué sur `1a7b09ffb` seule, celui de la release la couvre.
