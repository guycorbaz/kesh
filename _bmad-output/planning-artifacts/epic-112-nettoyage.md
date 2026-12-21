# Epic 112 — Nettoyage : issues sans risque

*Kickoff du 2026-12-20 (Opus 5.5).* Branche : `epic/112-nettoyage`.

**Lecture du code et base.** Les fiches se rédigent et se valident sur la branche de release de la 0.28.0 (`release/2026-12-22`), qui porte les Epics 108, 110, la partie close du 72 et la PR #2185 (règle du 2026-12-04 sur les fiches dont le code change dans un epic pas encore dans `main`). **Le développement part de `main` après l'entrée de la 0.28.0** : la branche d'epic, qui ne porte d'ici là que des fiches, est alors rebasée sur `main`.

**Release visée** : celle qui suit la 0.28.0 (numéro provisoire jusqu'au tag). **Sans migration.** L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

**Origine** : tri du 2026-12-20 (baisse du stock d'issues), ouverture et rédaction des fiches décidées par Guy le 2026-12-20. **Décompte au kickoff** (2026-12-20, `gh issue list`) : **898** issues ouvertes, dont **316** bugs (`bug` ou `known-failure`) et 2 P1 (#936, traitée par la 108-1 ; #2167, corrigée par Beat, PR #2185).

**Objectif** (recompté le 2026-12-21, après la passe 1 de validation) : **66 issues listées** (34 P3, 32 P4) ; dix d'entre elles sont déjà sorties du lot et restent ouvertes (#2164, #478, #498, #994, #1021, #731, #989, #1086, #1783, #1530 : 7 P3, 3 P4) ; **objectif : 56 issues fermées** (27 P3, 29 P4), dont #1077 et #1941, fermées avec preuve ; #1126 est conditionnelle (étape 0 de la 112-3), comme #2195 (étape 0 sur la trace, 112-4), #1780 (sort si `click()` rougit, 112-4), #2058 (sort si le toast couvre le bouton, 112-4) et #1941 (ne se ferme qu'une fois la phrase posée au `CLAUDE.md` par l'orchestrateur) : l'objectif de 56 suppose que ces cinq conditionnelles tiennent ; chacune qui sort fait baisser le nombre et se dit à la clôture. Le nombre de bugs fermés (24 à l'origine) est à **recompter par `gh` au kickoff du développement**, avec les labels. (À l'origine : 67 issues, 34 P3 et 33 P4 ; écart : −#1257, −#1943, +#2195.) Aucune règle métier, aucun contrat d'API ne change. **Une issue qui révèle un vrai défaut de comportement sort du lot** et suit son propre chemin.

## Stories

### 112-1-manuels-et-site — Manuels français et site (11 issues, dont 1 bugs)

- #1919 (P4) Manuel utilisateur : « QR Bill » subsiste dans la FAQ
- #1920 (P4) Manuel utilisateur : chapitres sans étiquette de section
- #1921 (P3) Manuel, glossaire : « Kesh ne comptabilise pas les frais de rappel » est faux depuis la v0.24.0
- #1448 (P3) Manuel d'administration, « Passer à la 0.19.0 » : « migration dirty au journal » ne correspond pas au message réel
- #1915 (P3) Manuel et écran : « Réconciliation automatique » alors que Kesh propose et l'utilisateur accepte
- #1264 (P4) Règlement groupé : « vérifiez le compte choisi » inexact pour un compte prérempli
- #1862 (P3) Manuel, chapitre Facturation : les puces reportées aux fusions n'ont ni marqueur de règle ni entrée à l'inventaire
- #2164 (P3) Manuels FR : une soixantaine de mentions « depuis la version X » dans le corps, contre la règle de rédaction
- #1839 (P4) Manuels : titres des encadrés « note » et « astuce » sous le contraste WCAG AA
- #1941 (P3) website/README.md : la liste de release ne dit pas de basculer le lien de la brochure anglaise
- #1801 (P3) [CR] Manuel d'administration : migrer ses livres depuis un autre logiciel par un agent IA (API REST et MCP)

### 112-2-documentation-et-gardes — Documentation du dépôt, commentaires, gardes de textes (12 issues, dont 5 bugs avant la sortie de #1943 : à recompter par `gh`)

- #1274 (P4) [Docs] Guide de l'API et manuels : numéros de story à remplacer par des numéros de release (sections antérieures à la 0.19.0)
- #1427 (P3) Documentation : copies de planning disant encore kesh-qrbill « zéro dépendance interne » et kesh-report sans dépendance sur kesh-qrbill
- #1794 (P4) Commentaires de tests et du lecteur i18n : numéros de ligne de +layout.svelte périmés
- #1139 (P3) Doc de Invoice::paid_at : « peut porter l'heure de l'époque » (avant la v0.12) non établi au code
- #1384 (P4) amount-entry-centimes.ts : le doc-comment cite « 10.01000 » comme forme acceptée par le serveur, qui la refuse
- #1942 (P3) Garde G19 : les liens releases/download, blob/vX.Y.Z et l'image gcorbaz/kesh:X.Y.Z du site ne sont pas contrôlés
- #2044 (P3) Garde G18 : le motif « deux sociétés » n'est pas cherché
- #1995 (P4) Frontend : la garde des libellés en dur ignore les textes réservés aux lecteurs d'écran
- #1134 (P4) Garde audit_acteur : le sens « liste → code » (référence évanouie) n'est exercé par aucune sonde
- #1135 (P4) Garde audit_acteur : la phrase de tête dit les colonnes Raison et appelant non lues, alors que seule leur vérité n'est pas contrôlée
- #1136 (P4) Garde audit_acteur : le test des références coûte 12,8 s (source réassainie pour chaque entrée)
- #1137 (P4) Garde audit_acteur : déplacer un handler d'un routeur administrateur vers un routeur comptable garde le compte à 1

### 112-3-tests-rust — Tests Rust : dates, fixtures, tests intermittents (14 issues, #1257 sortie ; bugs à recompter par `gh`)

- #1073 (P3) Fixture du solde d'ouverture : saisies citées par la fiche ou bornes utiles absentes (._5, 1._5, U+200B, U+FF10, 0001.234, -0.000)
- #1208 (P3) Tests sous faketime : cinq tests d'expiration rougissent, l'échéance vient du processus et NOW(3) de MariaDB
- #1209 (P3) Tests sous faketime : partiels_residuels_supprimes compare la date réelle d'un fichier à l'heure décalée
- #1210 (P3) E2E sous faketime : audit-log.spec.ts:61 rougit, created_at est posé par MariaDB et le filtre suit le jour du runner
- #1994 (P4) Tests de kesh-db : cinq décors posent DuplicatePolicy::Confirmed sans motif
- #1651 (P3) Saisie d'écriture : AC-7 et la mesure D3 ne couvrent pas le chemin avec projets par ligne
- #1256 (P4) Règlement groupé fournisseur : contrôle de plan (EXPLAIN) de locked_supplier_members
- #989 (P3) [KF-057] fiscal_year_creation_is_replayed_when_it_is_the_deadlock_victim rougit par intermittence (aucun témoin de rejeu)
- #1126 (P3) [KF-061] mcp_transport_e2e::abandon_au_delai_le_permis_reste_pris rougit lancé seul, passe dans la suite complète
- #1189 (P3) [KF-062] mcp_sends_repository::lister_rend_au_plus_deux_cents_lignes échoue parfois sur l'ordre (expires_at)
- #1140 (P3) Specs E2E : le jour de Zurich relu plusieurs fois dans un même test (course de minuit)
- #1141 (P3) accounts_e2e : la lecture unique du jour n'est exercée sous aucun instant limite (31 décembre)
- #1197 (P4) Tests : l'exercice de test « Exercice CI 2020-2030 » expirera le 2030-12-31
- #1205 (P4) Tests : les helpers de date relisent l'horloge à chaque appel ; un test qui chevauche minuit suisse le 31 décembre mélange deux années

### 112-4-tests-e2e-et-recette — Tests E2E et outillage de recette (16 issues avec KF-076, dont 7 bugs)

- #1077 (P3) E2E : aucune spec ne parcourt « Éclater » (réconciliation) jusqu'à l'écriture
- #1780 (P4) E2E relevé de carte de crédit : l'option du champ de compte est choisie par dispatchEvent('mousedown'), non par un vrai clic
- #2037 (P4) E2E : la recherche du compte 1000 recopiée dans quatre specs, au lieu du helper caisse
- #2161 (P3) Liste des factures : aucun test pour une suppression réussie suivie d'une relecture en échec
- #478 (P3) [KF-053] E2E : /login rend la page SvelteKit « Erreur 500 » en cours de suite — une douzaine de specs expirent sur #username
- #498 (P3) [KF-054] products.spec.ts:166 — « Créer » reste désactivé 30 s, par intermittence, dans la suite complète
- #994 (P3) [KF-058] backup-restore-new-install.spec.ts:140 rougit quand KESH_E2E_CAPTURES_DIR est posé
- #1021 (P3) [KF-059] E2E : un verrou tenu deux minutes après export-global.spec.ts fait expirer seedTestState (fiscal-year*)
- #2058 (P3) [KF-070] fx-entries.spec.ts:457 : un toast d'erreur intercepte le clic sur l'envoi de l'écriture (intermittent)
- #2159 (P3) [KF-075] E2E invoices-paiement.spec.ts:118 : lecture de la liste avant le rechargement filtré (course du test)
- #1967 (P4) recette-montee.sh : aucune mutation ne prouve la branche « joué en phases 2 et 5 »
- #1969 (P4) Scripts : constats shellcheck de niveau warning à compter, corriger, puis seuil de la CI à relever
- #1503 (P3) perte-assumee.sh : une ligne de diff qui commence par « --- » ou « +++ » est prise pour un en-tête et ignorée
- #1502 (P4) Recette de montée : le juge des mutations ne borne pas les échecs collatéraux
- #731 (P3) Manuels : aucun contrôle ne détecte un listing coupé par un saut de page (les \needspace ne tiennent que la mise en page du jour)
- #2195 (P3) [KF-076] supplier-internal-number.spec.ts:142 : la liste est lue avant la réponse du tri *(ajoutée à la passe P1 du 2026-12-21)*

### 112-5a-frontend-textes-et-factures — Frontend : textes, i18n et écrans de facture (9 issues, dont 3 sorties du lot)

- #1960 (P4) Assistant : le mode Guidé promet des « confirmations avant actions » qui n'existent pas
- #2078 (P4) Rapprochement groupé : le champ de recherche promet une recherche par référence qu'une facture client n'offre pas
- #1775 (P4) Libellés français en dur dans les écrans de facture (fiche, modification, formulaire, échéancier)
- #1222 (P3) Assistant : la page « Configuration terminée » ne dit pas que le compte créanciers est resté vide
- #1206 (P4) Assistant : l'écran d'échec de la finalisation n'offre un lien que vers Facturation, pas vers Comptes bancaires
- #2048 (P4) Facture client : le titre « Lignes » saute un niveau (h3 sans h2)
- #1086 (P4) Catalogue fr-CH : aucune espace insécable autour des guillemets « », qui se retrouvent seuls en fin de ligne
- #1783 (P4) it-CH : messages hors refus encore adressés au « tu » ou au « Lei » (le « voi » est la forme retenue)
- #1530 (P4) Duplication : Mots d'interface répétés sous des clés différentes dans les replis

### 112-5b-frontend-accessibilite — Frontend : accessibilité, contours et compte archivé (4 issues)

- #1925 (P4) Rappels : un compte des frais archivé s'affiche « #6 » dans le sélecteur au lieu de son nom
- #1992 (P3) Interface en allemand, italien ou anglais : la page se déclare toujours en français aux lecteurs d'écran
- #1993 (P4) Boutons à contour : la bordure se distingue mal du fond (1,23:1)
- #1998 (P4) Liste vide : le bord pointillé est presque invisible (contraste 1,23:1)

*La 112-5 d'origine (13 issues, sept modules de production) est scindée en 112-5a et 112-5b par la règle de splitting préventif (signal déclaré au Project Lead ; décision de l'orchestrateur du 2026-12-21, à confirmer par Guy) : quatre modules pour la 5a, trois pour la 5b, aucune issue en double. Les numéros 112-6 (#1086, espaces insécables) et 112-7 et 112-8 (#1783, italien) sont réservés aux stories qui reprendront les issues sorties.*

## Sorties du lot après la validation (passe 1, 2026-12-21)

*Décisions de l'orchestrateur du 2026-12-21, à confirmer par Guy.* Ces deux issues quittent les listes ci-dessus et **restent ouvertes** :

- **#1257** (P4), ex-112-3 : son remède (`DbError::Invariant`) change un refus par proposition en erreur 500, contraire au *Pattern batch* du `CLAUDE.md` ; ce n'est pas une issue sans risque. Elle suit le chemin d'un défaut de comportement : une story de correction à elle.
- **#1943** (P3), ex-112-2 : en attente des questions 4 et 5 de Guy (PDF anglais commités, point 4-bis de `CLAUDE.md`) ; règle « une issue, une release » : pas de résolution par morceaux.

**Entre** : #2195 (KF-076), 112-4.

## Consignes par story

- **112-1** : #2164 (une soixantaine de mentions « depuis la version X ») peut se découper à la fiche ; #1801 est une rédaction (chapitre du manuel d'administration) ; #1915 et #1264 touchent aussi les catalogues i18n. Aucun nom de logiciel ni d'entreprise tiers.
- **112-2** : #1134 à #1137 touchent `audit_acteur_garde.rs`, refondue par la 110-2 : relire chaque prémisse ; #1942 et #2044 touchent `textes_coherents.rs` (#1943, sortie du lot, aussi).
- **112-3 et 112-4** : un test intermittent (KF) dont la cause ne s'établit pas **sort du lot** ; on ne ferme jamais au jugé, on n'allonge pas un délai en guise de correctif.
- **112-5a et 112-5b** : #1783 (it-CH, « voi ») est large ; #1993 et #1998 (112-5b) se contrôlent par la recette visuelle. #2078 (112-5a) recoupe #1264 (112-1) : ordre de fusion 112-1 puis 112-5a.

## Dépendances et recoupements

- **Dépend de** la 0.28.0 dans `main`. Ne bloque rien.
- **Epics 70 et 80** : `crates/kesh-api/tests/textes_coherents.rs` ↔ 112-2. **Epic 77** (manuels) : chapitres ↔ 112-1. **Epic 111** : catalogues i18n ; 111-3 ↔ 112-4.
- **Contributeur** : liste soumise à l'agent de Beat le 2026-12-20, avant la rédaction des fiches.

## Gates

Gate complet et E2E complet à la clôture de chaque story ; recette visuelle pour la 112-5a et la 112-5b (`kesh-gate-logs/e112/`).
