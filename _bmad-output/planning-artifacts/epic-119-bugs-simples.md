# Epic 119 — Bugs simples, vague 1 (v0.31.0)

> **Numéros de version décalés le 2026-12-27** (décision du Project Lead). La release du 29 décembre devient la **0.30.0** (un comportement de l'API y change, #2302), la TVA et l'Epic 41 la **0.31.0**, les loyers la **0.32.0**, la release consacrée aux bugs la **0.33.0**, les Epics 72 et 62 et la file d'envoi (#1815) la **0.34.0**. Ce fichier est à jour ; son Change Log et les fiches citent les anciens numéros.

*Composé le 2026-12-27 (Opus 5.6), sur `main` à `d739ad788`.* Branche : `epic/119-bugs-simples`, partie de `origin/main`.

**Release visée** : v0.31.0 (9-10 janvier 2027 ; numéro provisoire), celle de la TVA. Le développement commence après la v0.30.0. **Ni migration, ni changement du contrat de l'API, ni règle comptable changée.** L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

**Il ne retarde jamais une release.** Une story non close à la coupure sort avec ses issues vers l'epic de bugs suivant.

## Décisions de Guy (2026-12-27)

- **Le but est de baisser sérieusement le stock de bugs ouverts** : 268 ce jour.
- **Un epic de correction de bugs simples part avec chaque release**, un seul par release. Il remplace l'epic de nettoyage : les vrais bugs d'abord, un peu de nettoyage s'il reste de la place. Les loyers (v0.32.0) gardent leur date et passent avant lui.
- **On ne touche pas à la TVA pour l'instant.**
- **Neuf questions, neuf réponses** (§ *Réponses de Guy*) : six issues de plus en vague 1, cinq en vague 2.
- **La v0.33.0 (février) est entièrement consacrée aux bugs** : les bugs qui demandent un vrai travail (annexe : 67, moins #1399 avancée à la vague 2), les plus gênants d'abord, et le reste des simples. Aucune grande nouveauté.
- **Les Epics 72 et 62 et la file d'envoi (#1815) passent à la v0.34.0.**

| Release | Bugs |
|---|---|
| v0.31.0 | **vague 1 : cet epic** |
| v0.32.0 (loyers) | vague 2 : l'epic de bugs suivant, annoncé ci-dessous ; ni numéro ni clé au registre avant son kickoff |
| v0.33.0 | release de bugs : l'annexe, et le reste des simples |

## Décompte et objectif

Relevé par `gh issue list` le 2026-12-27 : **803** issues ouvertes (798 au tag v0.29.0), dont **268** bugs (`bug` ou `known-failure`).

Le tri du 2026-12-27 a relu au code 253 des 268 bugs, en cinq lots (`kesh-gate-logs/e119/tri-1.md` à `tri-5.md`) : 89 fermes, 39 conditionnelles, 9 déjà corrigées, 66 qui demandent un vrai travail, 49 réservées, 1 doublon (#1399).

**Objectif de la vague 1 : 53 bugs fermés** : les 44 fermes, cinq conditionnelles que Guy a levées le 2026-12-27 (#1416, #1344, #942, #999, #1714), et trois que l'agent du contributeur a rendues libres le même jour (#1816, #1831, #1487), et une issue neuve sur le fichier pain.001, trouvée par la validation. **56 issues listées**, avec trois autres hors de l'objectif : #2290 (P2) et #1006, levées au code, et #1400, dont une part reste ouverte (voir la 119-1).

**Bilan net attendu : 30 à 40 bugs de moins du fait de l'epic**, non 53 (estimation). Ce qui le fausse :

- **les bugs que l'epic fera ouvrir** : la préparation de l'Epic 118 en a ouvert huit pour quatorze issues retenues ; à ce rythme ou un peu moins, dix à vingt ici ;
- **les bugs neufs venus d'ailleurs** : du 13 au 26 décembre, 95 bugs ouverts et 141 fermés ; 57 des 92 issues `bug` ouvertes dans ces deux semaines le sont encore (seize portent sur la TVA). **À ce rythme, la vague 1 seule ne fait pas baisser le stock** : la baisse vient de la somme des epics ;
- les stories sorties à la coupure.

Les 9 déjà corrigées se ferment sur preuve, hors de l'epic et de son compte : #1104, #1367, #1368, #1495, #1764, #1830, #1965, #2094, #2203.

## Dérogation : plusieurs défauts de comportement par story

La règle « une issue par story » tient pour les défauts de comportement. Guy a voulu, le 2026-12-27, un epic de bugs *simples* groupés. Garde-fous :

- chaque issue a son commit, son test rouge puis vert, et sa ligne au Dev Agent Record ;
- **une issue qui se révèle moins simple sort aussitôt**, sans bloquer la story : règle à décider, migration, code d'erreur neuf, second module inattendu, ou défaut né de son propre correctif ;
- cinq modules au plus par story.

Pas de story de solde, comme à l'Epic 114 : la dette d'une story se règle dans la story.

## Vague 1 : six stories

Développables en parallèle : **aucun fichier de code n'est nommé par deux stories**. Prémisses relues à `d739ad788` ; les lignes citées sont celles de ce commit. « (l) » : conditionnelle levée au code ; « (G) » : levée par Guy.

Chemins : `R` = `frontend/src/routes/(app)`, `F` = `frontend/src/lib/features`, `A` = `crates/kesh-api/src`.

### 119-1-doublons-contacts-pdf-serveur (11 : 6 fermes, 1 levée, 3 G, 1 neuve)

Modules : kesh-core, kesh-api, kesh-db, kesh-qrbill, kesh-payment.

| Issue | Prio | Prémisse relue | Geste |
|---|---|---|---|
| **#1415** | P4 | `kesh-core/src/payment_text.rs:44` : `normalize_supplier_invoice_number` ne retire que les sept blancs, ni U+00AD, U+2060, U+200C ni U+200D | Les retirer dans cette seule fonction ; `is_payment_blank` ne change pas (tenu à l'identique de l'écran). Les factures déjà saisies sont couvertes : la comparaison normalise les deux côtés (`supplier_invoices.rs:721-745`). **En tête de l'epic** |
| #1416 (G) | P4 | même fonction : ni NFC ni NFKC ; « FA‑12 » (U+2011) et « FA-12 » passent pour deux numéros | Composer en NFC, replier la pleine chasse et les tirets typographiques. **Pas de NFKC : les exposants restent distincts** (« A² » n'est pas « A2 »), un faux doublon refuserait une vraie facture. Le numéro enregistré ne change pas |
| #946 | P2 | `A/main.rs:111` : aucune lecture de `VERSION()` dans `crates/` | Avertir au journal sous MariaDB 10.7, sans refuser de démarrer |
| #2290 (l) | P2 | `company_dunning_settings.rs:342` : `INSERT` des trois niveaux sans regarder ceux qui existent | Voir ci-dessous |
| #1411 | P4 | `A/routes/contacts.rs:440-460` : nom rogné, jamais mis en NFC (`products.rs:312` et `invoices.rs:690` le font) | NFC au nom et à l'adresse, **pas au numéro de client** (unicité). Étape 0 : reproduire, l'issue ne l'a pas fait |
| #1407 | P4 | `A/helpers.rs:80` : seul `is_invisible` est jugé | Juger aussi `is_hidden_format` ; un test par famille ; phrase du manuel |
| #2178 | P4 | `kesh-qrbill/src/pdf.rs:462` : 32 caractères, non une largeur | Couper à la largeur (`largeur_mm`, `META_LARGEUR`) ; le test vers `:5229`, qui épingle le débordement, se réécrit |
| #1229 | P4 | `pdf.rs:354` et `:804` : 46 caractères ; un texte en capitales larges déborde | Couper à la largeur |
| #942 (G) | P3 | `kesh-qrbill/src/validation.rs:332` : seuls U+2019 et U+2014 s'ajoutent au § 4.1.1 ; `texte.rs:27`, `texte_code`, ne replie qu'eux | Admettre et replier aussi U+2018, « “ », « ” », U+2013 et les traits de #1400 (« … » reste refusé, voir ci-dessous) ; composer les formes décomposées à l'émission |
| #1400 (G) | P3 | `texte.rs:62` : `repli` ignore U+2212, U+2010 et U+2011, retirés à l'encodage | Les imprimer « - », lignes chiffrées et commentaires compris |
| #2296 (neuve) | P2 | `kesh-payment/src/pain001/mod.rs:111` : `leaf()` écrit les noms tels quels ; une apostrophe typographique rend le fichier non conforme au schéma de SIX (prouvé par `xmllint`) | Composer et replier à l'écriture du fichier, avant le contrôle des longueurs |

- **#2290, condition levée** : l'issue laisse la fiche dire si les niveaux manquants se complètent. Proposition : **ne pas compléter**. S'il existe déjà un niveau, Kesh n'en ajoute aucun et note le semis comme fait : il n'invente pas de rappels que l'utilisateur n'a pas voulus.
- **#1416** : le contrôle des doublons **refuse** ; la règle s'écrit au manuel, exposants compris.
- **#942 et l'issue neuve #2296 sortent ou partent ensemble** : #942 seule laisserait entrer plus de noms fautifs dans le pain.001. Les caractères qu'on ne sait pas remplacer (grec, cyrillique) : question portée par #2297, v0.32.0, hors de la story ; au PDF, #2298, « Plus tard ».
- **#942** : « … » deviendrait trois points, donc un texte plus long : il reste refusé, et le manuel le dit (tranché le 2026-12-27). Elle change aussi des fichiers de tests communs avec la TVA, l'Epic 41, l'Epic 115 et la 118-8 (liste à la fiche). Composer à l'émission couvre les contacts comme l'assistant, sans toucher `onboarding.rs` (119-2).
- **#1400** : le grec et le cyrillique disparaissent toujours. Ouvrir une issue pour cette part avant de fermer #1400 : solde nul, d'où sa place hors de l'objectif.
- **#942 et #1400** : les empreintes ne doivent pas bouger. Aucun des signes repliés n'y est saisi, relevé sur `main` et sur la TVA ; seul « … » y paraît, celui que Kesh ajoute en coupant un texte trop long (`rendu_avant_apres.rs:966`) : **ne pas replier celui-là**. Le rendu des factures non figées change, ce que Guy accepte.
- **C'est la plus grosse story.** Si elle tarde, #1400 et #942 sortent les premières.
- **Contrainte** : les empreintes `rendu_avant_apres.rs` et `rendu_numero_long.rs` sont changées par la TVA. Elles doivent rester vertes **sans être touchées**.

### 119-2-assistant-et-comptes-bancaires (12 : 10 fermes, 1 levée, 1 G)

Modules : kesh-api, assistant (frontend), comptes bancaires (frontend).

| Issue | Prio | Prémisse relue | Geste |
|---|---|---|---|
| #1002 | P3 | `A/routes/onboarding.rs:681` : compte lié jugé sur le pool, `require_postable = true` même pour un lien inchangé | Contrôler dans la transaction, et ne juger qu'un lien qui change, comme le `PUT` |
| #1039 | P3 | même étape : aucun appel à `recheck_ledger_type_in_tx` | L'appeler dans la transaction (`pub(crate)`) |
| #1703 | P3 | `A/routes/bank_accounts.rs:1087` : `postable` jugé avant la transaction ; `locked_ledger_type` (`:495`) ne le relit pas | Le relire sous verrou à la création. `accounts::fee_account_facts_in_share_mode` le rend déjà : **`accounts.rs` ne se touche pas** (Epic 80) |
| #1345 | P4 | `onboarding.rs:551` : « prénom nom » jugé comme un nom de société | Message propre à la personne physique, même code, même statut |
| #1344 (G) | P3 | `routes/onboarding/+page.svelte:196-203` et `onboarding.rs:551` : prénom et nom priment, la raison sociale saisie est perdue sans un mot | Griser l'autre côté, à l'écran seulement : voir ci-dessous |
| #1004 | P3 | `routes/onboarding/+page.svelte:236-300` : rien n'est repris du compte principal existant | Préremplir banque, description et compte lié |
| #1006 (l) | P4 | `:480` : envoi ignoré pendant le chargement ; `:862-878` : seul « Enregistrer » se grise | Texte de chargement près du bouton. « Configurer plus tard » reste actif, comme aujourd'hui : rien à décider |
| #1359 | P3 | `R/bank-accounts/+page.svelte:1033` : le `catch` affiche l'erreur, sans relire ; aucune unicité de l'IBAN en base | Après une issue inconnue, relire la liste et avertir (`isUnknownOutcome`) ; ne rien fusionner |
| #1361 | P3 | `F/bank-accounts/BankAccountJournalLinkForm.svelte:97-125` : le `catch` garde la version périmée | Sur 409, relire le compte, montrer la valeur relue, adopter sa version |
| #2183 | P3 | `R/bank-accounts/+page.svelte:663` : pas d'appel à `refreshAfterVersionConflict` | L'appeler avec `closeIfStale` |
| #1816 | P4 | `R/bank-accounts/+page.svelte:1499` : `maxlength` coupe le libellé collé ; le refus de `:738` ne se voit jamais | Retirer l'attribut |
| #1831 | P4 | `A/routes/bank_accounts.rs:748` : le refus ne dit ni le caractère ni sa place | Les nommer, comme pour la description (`:577`) ; même code, quatre locales |

- **#1344, dessin de Guy** :
  1. dès que la raison sociale est remplie, prénom et nom sont grisés ; dès que le prénom **ou** le nom l'est, la raison sociale est grisée ; un champ fait de blancs compte pour vide ;
  2. vider le champ rouvre l'autre côté ;
  3. une courte phrase d'aide, liée au champ, dit pourquoi il est grisé (quatre locales, manuel) ;
  4. **si les trois sont remplis** (données déjà enregistrées, remplissage automatique du navigateur), personne n'est bloqué : prénom et nom priment et restent modifiables, seule la raison sociale est grisée, sa valeur visible ;
  5. le serveur ne change pas.
- **#1359, étape 0** : établir si le second envoi, avec un solde d'ouverture, passe une seconde écriture d'ouverture. Si oui, l'issue sort et suit la voie d'un P1.
- **Contrainte** : `onboarding_audit_e2e.rs` est changé par la TVA et par l'Epic 41 : les tests neufs vont dans un fichier neuf.

### 119-3-factures-articles-avoirs (8 fermes)

Modules : factures client, articles, contacts, avoirs, envois MCP.

| Issue | Prio | Prémisse relue | Geste |
|---|---|---|---|
| #1007 | P3 | `R/invoices/due-dates/+page.svelte`, `handleSettleConfirm` : trois branches posent `markOpen = false` sans regarder la ligne ouverte | Ne fermer que si `markTarget` est la ligne envoyée |
| #963 | P4 | même fonction : `markError` posé sans ce contrôle ; `F/mcp-sends/McpSendDetail.svelte`, `charger` : `texteNonRepris = null` d'emblée | Même garde ; ne pas effacer le texte non repris |
| #2137 | P3 | `initFromUrl` : `catch { contactFilter = null }` | Garder le filtre par l'identifiant du contact, avec un avis ; même défaut et même correctif à la liste des factures (`R/invoices/+page.svelte:131`) |
| #1988 | P3 | `due-dates`, `contacts`, `products` : aucun repli ; `R/invoices/+page.svelte:249-257` l'a | Recopier le repli |
| #2228 | P3 | `R/products/+page.svelte:855` : `formatPrice` | Corriger `formatPrice`, à l'identique de l'Epic 70 |
| #2226 | P3 | `lib/components/invoices/ProductPicker.svelte:118` : `formatInvoiceTotal` | `formatExactAmount` |
| #2136 | P3 | `R/credit-notes/+page.svelte` : `listCreditNotes({ limit: 100 })`, `total` ignoré | Composant `Pagination`, total du serveur |
| #962 | P4 | `McpSendDetail.svelte`, `charger` : un 404 pose `detail = null`, l'édition disparaît | Garder et montrer le texte saisi |

- **Contrainte** : `contacts-page.test.ts` est changé par la TVA : test du repli dans un fichier neuf.

### 119-4-lots-imports-rapprochement (10 : 9 fermes, 1 G)

Modules : lots de paiement, factures fournisseur (liste et import), rapprochement, champ de compte.

| Issue | Prio | Prémisse relue | Geste |
|---|---|---|---|
| #2139 | P4 | `R/payment-batches/+page.svelte:294` : `void load(0).catch(() => {})` | Dire l'échec de la relecture à côté de l'avis, avec *Relire* |
| #2229 | P3 | `:503` : `loading \|\| pageLoading` démonte la pagination | La garder montée pendant la lecture |
| #916 | P4 | `:168-180` : `fetchOpenInvoices` ne compare pas le total d'une page à l'autre | Cas rare sans effet sur les comptes : une phrase au manuel, pas de code |
| #947 | P4 | `R/supplier-invoices/+page.svelte:115-128` : un blanc seul est effacé par la synchronisation | Ne pas l'effacer. Les deux autres points de l'issue durent quelques millisecondes : angles morts à écrire |
| #1012 | P4 | `R/supplier-invoices/import/+page.svelte:290` : `discardedHere = []` au `finally` | Le vider au début de `runImport` |
| #1412 | P4 | `F/reconciliation/LinkSettlementModal.svelte:183` : `if (!open) onSuccess()` | Fenêtre non fermable pendant l'envoi |
| #1417 | P4 | `ManualMatchModal.svelte:148` : ni session ni blocage d'Échap | Même geste |
| #1418 | P4 | `TransactionSplitModal.svelte:342` : de même | Même geste |
| #999 (G) | P4 | `CounterpartyClaimNotice.svelte` : l'avis suit le rôle du compte, jamais le sens de l'opération | Recevoir le sens des deux fenêtres qui l'emploient ; aucun avis pour une sortie sur les débiteurs ni pour une entrée sur les créanciers |
| #2230 | P4 | `F/journal-entries/AccountAutocomplete.svelte:467-476` : Échap absorbé dès que `open` ; même effet à `F/reconciliation/GapTreatmentPanel.svelte:159-174` | L'absorber seulement si la liste est visible ou un texte en cours de frappe ; retirer le drapeau du panneau |

- **Contrainte** : `ReconciliationProposals.svelte` est changé par la TVA et par l'Epic 116. Le geste reste dans les trois fenêtres ; la « relecture différée » que proposent les issues est écartée. Même motif que la 118-2.

### 119-5-rapports-et-controle-des-milestones (8 : 7 fermes, 1 G ; et un outil)

Modules : `R/reports/+page.svelte` et ses tests ; connexion ; `scripts/` et la CI ; kesh-db et kesh-api pour #1487 ; kesh-report pour #1442, venue de la 119-1. Cinq travaux sans fichier commun, chacun dans ses commits.

| Issue | Prio | Prémisse relue | Geste |
|---|---|---|---|
| #1711 | P3 | `ledgerQuery` et `generateLedger` ignorent `ledgerPeriodValid` (`:1404`) | Les y faire passer ; griser *Générer* |
| #1715 | P3 | `:386` : garde sur `!loading` et `inFlightTab !== activeTab`, pas sur `refreshing` | Ne redemander que sans demande en vol |
| #1717 | P4 | `exportReport` et `exportAgedCsv` posent `errorMsg` sans regarder l'onglet | Retenir l'onglet de départ |
| #1719 | P4 | `:655`, `:683`, `:709` : `loading = true` même quand un rapport est affiché | Employer `refreshing` |
| #1721 | P4 | `ledgerPeriodInvalid` n'est pas recalculé par `selectTab` | Le recalculer à l'entrée sur l'onglet ; invite si la période est incomplète |
| #1714 (G) | P3 | `R/+layout.ts:11` : renvoi à `/login` sans l'adresse demandée ; `routes/login/+page.svelte:88` : `goto('/')` | Passer l'adresse demandée et y revenir après la connexion |
| #1487 | P4 | `kesh-db/src/repositories/fx_revaluation.rs:597-615` : `revaluation_label` écrit toujours « (non réalisé) » | « (réalisé) » quand le solde en devise du compte est nul (`devise_net`) ; voir ci-dessous |
| #1442 | P4 | `kesh-report/src/project_report.rs:438` : `round_dp(2)`, au pair | `MidpointAwayFromZero`, test au demi |

Page délicate : #1716, #1720 et #1723, qui touchent son historique et ses gestes du pointeur, attendent la vague 2.

**#1714 : une redirection ouverte serait une faille, donc un P1.** L'adresse de retour n'est suivie que si elle mène à une page de Kesh, **jugée après résolution** (même origine), non sur son texte : `//site`, `/\site`, `https:`, `javascript:`, les formes encodées et une adresse qui boucle sur `/login` mènent à l'accueil. Un test par forme. La revue nomme cet axe. Une session expirée en cours de travail (`api-client.ts`, changé par la TVA) garde son comportement.

**#1487** : un seul paramètre à `revaluation_label`, passé par ses deux appelants, l'aperçu (`A/routes/fx_revaluation.rs:525`) et la passation (`fx_revaluation.rs:910`), pour qu'ils disent la même chose. Seul le texte change : ni montant, ni compte, ni écriture passée. Test au dépôt : un compte soldé en devise, avec un reste en francs, donne « (réalisé) » ; les tests qui attendent « (non réalisé) » restent verts. Manuel : `comptabilite-multi-devises.tex`, § *La réévaluation de fin d'exercice*, qui dit aujourd'hui « non réalisés » pour tous les écarts.

**L'outil : `scripts/controle-milestones.sh <milestone> <borne>..<tête>`** (décision de Guy du 2026-12-27). Il sert avant chaque release et à la rétrospective. Critères :

1. **Lecture seule** : aucune commande `gh` qui écrit. Il ne change rien et ne décide pas : une issue citée n'est pas forcément réglée.
2. Il compare les issues citées par les commits de la plage (`refs #N`) et par le corps de la PR (`closes` et variantes) avec celles du milestone, ouvertes et fermées.
3. Il affiche trois listes, chacune avec son nombre, chaque issue avec son titre, son état et son milestone : **A**, citées dont le milestone n'est pas celui demandé ; **B**, au milestone demandé et ouvertes ou non citées ; **C**, fermées depuis la borne, non citées, sans milestone ou à « Plus tard ». Il montre, il ne juge pas : aucun tri entre écart et cas normal (variante simple retenue à la validation, après deux défauts nés de correctifs).
4. Une référence à une PR n'est pas prise pour une issue.
5. Le corps de la PR de release se désigne par une option (`--pr <N>`). Sans elle, la sortie dit qu'il n'a pas été lu.
6. **Il échoue fermé**, code 2, message et aucune liste, si `gh` échoue, si le milestone ou la plage n'existe pas, ou si une liste atteint sa limite et peut être tronquée. Sinon le code est 0, quel que soit le contenu des listes.
7. Test `scripts/tests/controle-milestones.test.sh`, avec un `gh` factice et un dépôt jetable : un cas par liste, la pagination, et une lecture en échec. Le `gh` factice refuse toute commande qui écrit.
8. La CI lance ce test à côté des autres tests de scripts (`.github/workflows/ci.yml`) ; `shellcheck-scripts.sh` passe. Usage écrit à `docs/ci.md`.

### 119-6-reglages-et-roles (7 fermes)

Modules : modèles d'e-mail, plan comptable, profils d'import, exercices, bandeau partagé.

| Issue | Prio | Prémisse relue | Geste |
|---|---|---|---|
| #2091 | P3 | `R/settings/email-templates/+page.svelte:132` : `reloadCurrent` ne relit que la combinaison active | Relire aussi les niveaux hérités, sans écraser un brouillon modifié |
| #2096 | P3 | `fr-CH/messages.ftl:3952` et `:3954` : « remplacé par le modèle par défaut » | Texte propre à un niveau de rappel, quatre locales |
| #2135 | P3 | `R/accounts/groups/+page.svelte:89` : `.catch(() => [])` | Avis dans l'aperçu, avec *Réessayer* |
| #1931 | P3 | `R/accounts/+page.svelte:1278` : lien fixe `/settings/invoicing` | Lien selon le réglage ; `plan-comptable.tex` |
| #2177 | P3 | `F/bank-import/BankProfileForm.svelte:421` : aucun contrôle de rôle | Mode lecture : champs désactivés, bouton caché |
| #2181 | P3 | `F/fiscal-years/FiscalYearChecks.svelte:229-250` : quatre liens offerts à tout rôle, et un cinquième vers les documents à traiter (`:287`) | Ne pas les offrir à la Consultation |
| #940 | P3 | `DegradedBanner.svelte:14` et `db-unavailable-banner` (quatre locales) : « Base de données » | Texte qui ne nomme pas la cause |

## Recoupements

Recalculés le 2026-12-27 par `git diff --name-only origin/main...<commit>`.

**TVA (`8e056edc9`, 716 fichiers) et Epic 41 (`08ae2848f`, 129 fichiers)** : **aucun fichier de code ni de test des tableaux ci-dessus n'y figure, #942 excepté (tests, voir la fiche 119-1).** Seules exceptions, mécaniques :

- les quatre catalogues i18n et les chapitres du manuel : chaque story garde son bloc ;
- `frontend/src/lib/shared/i18n-keys.test.ts` et `lib/components/ui/notice-inventory.test.ts` : compteurs, à recompter après chaque fusion.

`crates/kesh-api/tests/textes_coherents.rs`, changé par la TVA, se lance mais ne se modifie pas. **À chaque clôture, rejouer le contrôle** sur le `git diff --name-only` réel de la story.

**Nos branches** :

| Branche | Fichier commun | Story | Suite |
|---|---|---|---|
| 118-3 | `R/contacts/+page.svelte` | 119-3 | blocs distincts : lecture de la liste ici, création là-bas |
| 118-5, 118-7 | `A/routes/bank_accounts.rs` | 119-2 | l'ouverture de transaction de `create_once`, à quelques lignes ; garder les deux |
| 118-8 | `company_dunning_settings.rs` | 119-1 | une constante là-bas, le semis ici |
| 116-5, 116-6 | `LinkSettlementModal.test.ts`, `ManualMatchModal.test.ts`, `TransactionSplitModal.test.ts` | 119-4 | tests seulement ; écrire les nôtres dans des fichiers neufs, sans attendre ces stories |
| Epic 72 | `contacts.rs`, `pdf.rs`, `R/contacts/+page.svelte` | 119-1, 119-3 | blocs distincts |
| Epic 70 | `R/products/+page.svelte`, `ProductPicker.svelte` | 119-3 | #2228 se corrige dans `formatPrice`, à l'identique de l'Epic 70 : pas de conflit |
| toutes (relevé du 27.12) | `.github/workflows/ci.yml`, `scripts/controle-milestones.sh` | 119-5 | ni la TVA, ni l'Epic 41, ni nos branches ne les changent |
| 80-5a, Epic 80 | `A/routes/fx_revaluation.rs`, `comptabilite-multi-devises.tex` | 119-5 | #1487 : autre bloc que la 80-5a (`blocker_de`) |
| Epic 115 (contributeur, en cours) | routes de la facture et du PDF, `InvoiceForm.svelte`, page d'une facture, `matching.rs` | 119-1 (#942, tests), à recontrôler pour 119-3 et 119-4 | le second arrivé adapte |
| 41-7 (contributeur) | `DocumentPreview`, `EntryDocuments`, `EntryDocumentsViewer`, `session-idle.svelte.ts` | aucune | — |
| 80-4b, Epic 91 | aucun | — | — |

L'Epic 118 et les loyers visent la v0.32.0 : **ce sont eux qui reprendront la vague 1**, non l'inverse. Dans `R/invoices/reminders`, `ManualReminderDialog` et `ReminderBatchReport`, l'epic ne touche rien.

## Avant de rédiger les fiches

1. **Fait le 2026-12-27** : liste soumise à l'agent du contributeur (règle du 2026-12-04). Aucun des 52 bugs d'alors n'est traité ailleurs.
2. Poser le milestone v0.31.0 sur les 56 issues (la neuve comprise, une fois ouverte), et v0.32.0 sur celles de la vague 2 à son kickoff.

## Critères de fin

1. Chaque issue retenue est corrigée, avec son test, ou sortie avec sa raison.
2. Gate complet et E2E complet verts à la clôture de chaque story ; Rust complet pour 119-1, 119-2 et 119-5 ; `textes_coherents` dès qu'un catalogue ou le manuel change.
3. Recette visuelle pour 119-2 à 119-6, et les PDF avant/après de la 119-1, captures hors du dépôt.
4. Règles visibles au manuel.
5. `git diff` vide sur `crates/kesh-db/migrations/` ; aucun code d'erreur, route ni champ d'API changé.
6. Bugs recomptés sur GitHub, avec l'écart à l'objectif et sa cause : issues fermées, issues ouvertes par l'epic, net.

## Vague 2 : l'epic de bugs suivant (v0.32.0)

Annoncé, non numéroté. Il part après l'entrée de la TVA, de l'Epic 41 et de l'Epic 118 dans `main` ; ses prémisses se relisent alors au code. **36 fermes, et cinq levées par Guy** :

| Lot | Issues | Attend |
|---|---|---|
| Fiche d'une facture client et saisie | #1009, #1219, #1465, #1835, #2047, #2138, #2202, #2276 | TVA, 118-7, Epic 70 |
| Fiche et saisie d'une facture fournisseur | #1018, #1019, #1214, #1649 | TVA, 118-3 |
| Écritures et avoirs | #1848, #2134, #2224, #2227, #2231 | TVA, Epic 41 |
| Menu et session | #903, #1881, #1882, #2176, #2205 | TVA, Epic 80 ; Epic 91 (menu) |
| Rappels et rapprochement | #2279, #2291, #2292, #2293 | 118-1, 118-2, TVA, Epic 116 |
| Montants du PDF de facture, à aligner à droite (G) | #1423, #1399 | TVA : `pdf.rs` n'y est pas changé, mais l'alignement oblige à réarrêter les empreintes de `rendu_avant_apres.rs`, qui l'est |
| Écriture manuelle (G) | #1213 | TVA et Epic 41 (`JournalEntryForm.svelte`) |
| Avoir dans la langue des factures (G) | #859 | TVA et Epic 41 (`credit_notes.rs`) |
| Facture fournisseur, « Sans TVA » (G) | #1765 | TVA (`SupplierInvoiceLine.svelte`) |
| PDF de rapports | #1637, #1642 | TVA |
| Divers | #555 (TVA), #1340 (Epic 41), #1086 (catalogue fr-CH entier, à passer en dernier) | — |
| Peu visibles, gardées pour la place restante | #860, #937, #992, #1035, #1070 | — |

**Objectif prévisible : 40** (36, et #1423, #1399, #1213, #1765). #859 n'y compte pas : le courriel de réinitialisation, son second point, part dans une issue à part.

**#1213, borne de Guy** : seules les espaces avant et après le montant sont ôtées, comme aux autres champs ; une espace au milieu reste refusée. Le message et le manuel le disent.

**Ajoutée par Guy le 2026-12-27 : #2092** (P2, déjà à v0.32.0). Prémisse vraie au code : `rule_mask_for` (`A/routes/reconciliation.rs:515`) ne connaît que trois défenses d'une règle, aucune par la référence QR. Une facture désignée par sa référence mais non candidate (paiement partiel) laisse donc proposer la règle. Elle reste simple **si** le geste se limite à ne pas proposer la règle : un refus à l'acceptation demanderait une raison neuve dans l'API. Hors de l'objectif pour ce motif. Attend la TVA et la 116-6 (même fichier).

**#1888** (P3), rendue libre par le contributeur le 2026-12-27 : les entrées PayPal, Wise et Stripe du menu s'affichent sans aucun compte de ce type. Prémisse vraie (`R/+layout.svelte:159-163`), mais l'affichage constant y est **écrit comme voulu** (38-11d, AC-3). Elle va en vague 2, lot *Menu et session* : le fichier est changé par la TVA et l'Epic 80, le menu par l'Epic 91, et il faut lire les comptes à chaque ouverture. Règle proposée : l'entrée paraît dès qu'un compte non archivé de ce type existe, **clos compris**, sa revue restant utile ; si la lecture échoue, les entrées restent. Hors de l'objectif.

**Conditionnelles de la vague 2, hors de son objectif** :

- **P2, en tête** : #2273 (e-mail parti sans être enregistré ; à reproduire par un test, après la 118-8) et #2288 (session sans délai ; fichier de la TVA) ;
- **levées au code** : #1046 (prémisse en partie fausse : « – » est déjà refusé ; reste la tabulation), #1114 (avertissement à l'écran), #1360 (réduite aux clés d'API : les autres créations sont tenues par une unicité ou un contrôle en base), #1713 (relire l'état au clic), #1935 (retirer `aria-expanded`), #2075 (retour à la ligne, comme #1363), #2274 (après la 118-1) ;
- **condition technique à vérifier** : #647 (à scinder : la page de connexion reste en français), #989 (preuve par mutation), #1716, #1720, #1723 (essai au navigateur), #2179 (place disponible en page 1).

Total des conditionnelles : 8 en vague 1 (2 levées au code, 6 par Guy), 2 + 7 + 6 ci-dessus, 4 levées par Guy en vague 2 (#1423, #1213, #859, #1765 ; #1399 était comptée à part, en doublon), 4 rendues libres par le contributeur (3 en vague 1, #1888 en vague 2), 8 sorties, soit 39.

## Réponses de Guy (2026-12-27)

| Issue | Réponse | Où |
|---|---|---|
| #1416 | oui | 119-1 |
| #1344 | griser l'autre côté (son dessin) | 119-2 |
| #1423, #1399 | oui | vague 2 |
| #1400, #942 | oui | 119-1 |
| #859 | oui | vague 2 |
| #1714 | oui, vers une page de Kesh seulement | 119-5 |
| #1213 | oui, sauf si cela prête à confusion : bords du montant seulement | vague 2 |
| #999 | oui | 119-4 |
| #1765 | oui, après la TVA | vague 2 |

## Réponse du contributeur (2026-12-27)

Les quatre issues qui l'attendaient sont libres : **#1816 et #1831** entrent à la 119-2 (fichiers déjà ouverts par la story), **#1487** à la 119-5 (la plus légère, cinq modules avec elle), **#1888** en vague 2.

## Hors périmètre

**Neuf fermes sorties, déjà portées ailleurs** :

- **#2064** : lot A de la 118-6 ;
- **#1884** (91-1a1), **#1885, #1886, #1887** (91-1b) : menu et droits par rôle, un seul dessin ;
- **#1005, #1081, #1185** (91-2) et **#1138** (91-4) : planifiées, sans code à ce jour. Ni la TVA ni l'Epic 41 ne touchent les fichiers des trois premières : si elles quittent la 91-2 (dont cinq issues sur dix sont déjà livrées), #1005 peut entrer dans la 119-2, #1081 et #1185 dans la 119-4.

**Huit conditionnelles sorties** :

- #994 (118-5), #1822 (118-6), #1883 (91-1b) ;
- #1116 : le remède change un 400 en 409, contrat de l'API ;
- #579, #892, #954 : plusieurs points, dont un au moins relève de l'API, de l'audit ou des verrous ; à scinder d'abord ;
- #2036 : largeur minimale de l'application, relève de la nouvelle interface.

**#1907** (manuel : installation sans Docker) passe à « Plus tard » (Guy, 2026-12-27).

**La TVA** : aucune issue.

## Annexe : les 66 bugs de la v0.33.0

Les 66 « pas simples » du tri. #1399, soixante-septième à l'origine, passe à la vague 2 avec #1423. Les plus gênants d'abord. **Ce n'est pas la composition de la release** : elle se fera à son kickoff.

**P2** (2)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #957 | P2 | Factures déjà figées : partie paiement sans texte, adresse incomplète | régénérer un PDF figé se décide |
| #1057 | P2 | Journal d'audit : un appel MCP paraît au nom du créateur de la clé | migration ou décision |

**Ce que l'utilisateur rencontre** (24)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #1842 | P3 | Règlement : un jour d'avance toléré par l'API, pas par le dialogue | règle à choisir |
| #1181 | P3 | « Éclater » : avec beaucoup de lignes, le bouton sort de l'écran | composant partagé, à reproduire |
| #1038 | P3 | Deux comptes bancaires sur le même grand livre indiscernables au virement | règle de rapprochement |
| #827 | P3 | Mouvement comptabilisé sur un ancien compte de la banque | règle de rapprochement |
| #1034 | P4 | Écriture déjà rapprochée des deux côtés : plus signalée | signal neuf dans l'API |
| #939 | P3 | Archiver un compte désigné hors Facturation : aucun avertissement | codes neufs dans l'API |
| #987 | P3 | Compte de créance déjà lié à une banque : à refuser | refus neuf, règle métier |
| #1058 | P3 | Format de numéro sans année : bloque au deuxième exercice | règle à choisir |
| #1121 | P3 | Nom d'exercice compté 16 caractères au pire, 50 admis | règle de validation |
| #1811 | P3 | QR-facture reçue : QR-IBAN sans référence QR accepté | refuser ou signaler : à choisir |
| #952 | P3 | Adresse de la société : jeu de caractères et cas limites | refus neufs |
| #2275 | P3 | Rappels par lot : délai dépassé lu « Échec » | code neuf dans l'API |
| #644 | P3 | Une panne imprévue reste sans message | une vingtaine d'endroits |
| #1239 | P3 | Claviers Android : Entrée mal comprise dans les listes | à reproduire sur Android |
| #1484 | P3 | Compte cité par une règle : devise impossible à poser | règle des comptes en devise ; contributeur |
| #568 | P3 | L'annulation annoncée possible malgré un exercice postérieur clos | plusieurs modules, valeur neuve dans l'API |
| #76 | P3 | Rapprochement : un seul candidat montré | fonction d'écran ; choix antérieur de Guy |
| #1372 | P4 | Réponse perdue puis second clic : doublon de réglage | trois domaines, à scinder |
| #1373 | P4 | Réponse perdue lors d'une mise à jour | constat à mener écran par écran |
| #710 | P4 | Refus du serveur en français dans toutes les langues | environ 290 messages |
| #708 | P4 | Inutilisable sur téléphone | mise en page à concevoir |
| #2220 | P4 | PDF du journal : « (aucune écriture) » en français | tous les PDF de rapports sont en français |
| #1643 | P4 | Rapport par groupes : un groupe à zéro disparaît une fois refermé | contredit une décision passée |
| #1722 | P4 | Rapports au doigt : deux chargements | à reproduire sur iOS |

**Données, sauvegarde, base** (10)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #538 | P3 | Passage en production en gardant les données de démonstration | conception |
| #546 | P3 | Lignes orphelines des remises à zéro de la 0.12 | migration ou nettoyage |
| #911 | P3 | Sauvegarde complète : tout en mémoire | mesurer d'abord |
| #725 | P3 | Sauvegarde automatique : un tour figé tient le verrou | conception |
| #669 | P3 | Réglages de session de la base jamais appliqués en production | décision à portée large |
| #934 | P3 | Import CAMT : limites restantes de l'alias de clé | dépend de #669 |
| #747 | P3 | Portée de clé API acceptée en base, refusée par Kesh | migration |
| #838 | P3 | Annulation de rapprochement : interblocage possible | à établir par un test |
| #791 | P3 | Dépendance `printpdf` : avis de sécurité, non atteint | montée majeure |
| #1032 | P4 | Compte principal sans IBAN : contrainte à poser | migration |

**Session** (4)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #904 | P3 | Un onglet inactif ferme la session d'un onglet actif | second canal entre onglets à concevoir |
| #912 | P4 | Trois limites de l'avertissement d'inactivité | limites du navigateur |
| #1180 | P4 | Restauration : un autre onglet efface l'identité | conception |
| #1182 | P4 | Restauration : maintien de session hérité | limite assumée, à décider |

**API et MCP** (6)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #2000 | P3 | Route `/api/` absente : page HTML en 200 | statut HTTP changé |
| #1840 | P3 | MCP : 400 en texte brut | contrat MCP |
| #1347 | P4 | MCP : facture de plus de 84 lignes trop volumineuse | contrat MCP |
| #813 | P4 | Montants à échelle variable (« 0.0000 ») | contrat de l'API |
| #796 | P4 | Prompts MCP : 409 pour l'administrateur | risque accepté |
| #1119 | P4 | `{SEQ:+4}` refusé à l'écran, accepté par le serveur | règle ou non-lieu à décider |

**Audit, norme et reliquats** (6)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #1130 | P3 | Audit : `None` positionnel hors de la garde | 21 signatures, deux modules |
| #1132 | P4 | `kesh-seed` : `None` passé à `mark_emailed` | dépend de #1130 |
| #956 | P4 | QR-facture : écarts mineurs de contrôle | points de norme, sans chemin de production |
| #1234 | P4 | QR-facture : informations de facturation non imprimées | fonction à venir |
| #913 | P4 | Lot de paiement : lecture sans borne | borner ou paginer ; cas hypothétique |
| #893 | P4 | Dix-neuf points de la revue de la 0.17.2 | à scinder |

**Tests et outillage** (14)

| Issue | Prio | Défaut | Pourquoi ce n'est pas simple |
|---|---|---|---|
| #97 | P3 | Assistant et mode expert : délais de 30 s | cause inconnue |
| #478 | P3 | `/login` rend une erreur 500 en cours de suite | cause inconnue |
| #498 | P3 | `products.spec.ts` : « Créer » reste grisé | cause inconnue |
| #1021 | P3 | Verrou de deux minutes après l'export | cause inconnue |
| #1126 | P3 | Test MCP rouge lancé seul | cause non établie |
| #1490 | P3 | Connexion lente en build de dev | cause supposée, non mesurée |
| #1791 | P3 | Renvoi à `/login` après la préparation | cause non établie |
| #1867 | P3 | Balance par groupes : cellules vides en suite complète | cause non établie |
| #2013 | P3 | Connexion interrompue, sporadique | cause non établie |
| #2225 | P3 | `/login` interrompu par « session_expired » | cause inconnue |
| #310 | P3 | Base de gate piégée après un run réussi | à reproduire |
| #699 | P3 | Droits perdus par un conteneur créé depuis un worktree | prévention à concevoir |
| #125 | P3 | Couverture des routes | à remesurer |
| #126 | P3 | Couverture du frontend | politique de tests à décider |

## Change Log

- **2026-12-27** — Epic composé. Prémisses des 46 premières issues de la vague 1 relues au code. Aucune prémisse fausse parmi elles ; deux corrections au tri : #1703 se fait sans toucher `accounts.rs`, et #1412 reste dans sa fenêtre. Décisions de Guy du même jour portées : un epic de bugs par release, v0.32.0 consacrée aux bugs, contrôle des milestones (outil à la 119-5), #2092 en vague 2.
- **2026-12-27, réponses de Guy** — Six issues entrent en vague 1 (#1416, #1344, #942, #1400, #999, #1714), cinq en vague 2 (#1423, #1399, #859, #1213, #1765). Objectif : 44 → 49. Recoupements corrigés : 116-5 et 116-6 (tests de trois fenêtres) et 118-7 (`bank_accounts.rs`), que la première version disait sans fichier commun.
- **2026-12-27, réponse de l'agent du contributeur** — Les 52 issues sont confirmées ; #1816, #1831 (119-2) et #1487 (119-5) entrent en vague 1, #1888 en vague 2, prémisses relues au code. Objectif : 49 → 52, 55 issues listées. #1416 et #942 alignées sur la fiche 119-1. Recoupements : Epic 115 et 41-7 ajoutés, 80-5a corrigée.
- **2026-12-27, validation P1 des 119-1 et 119-2** — Une issue neuve (pain.001 et signes typographiques, P2, numéro à venir) entre à la 119-1, liée à #942 ; #1442 passe à la 119-5. Objectif : 52 → 53, 56 issues listées.
