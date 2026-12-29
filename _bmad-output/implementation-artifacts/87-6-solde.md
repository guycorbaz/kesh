# Story 87-6 : Solde de l'Epic 87

Status: split

*Découpée en 87-6a et 87-6b le 2026-12-24 : 87-6a (code et tests, `87-6a-solde-code.md`), 87-6b (textes, en dernier).*

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception de la TVA opposable). Fiche écrite le
2026-12-10 en mode non interactif, en même temps que les fiches 87-1a à 87-5b, qui peuvent encore bouger (à la rédaction, seules
87-1a, 87-1b et 87-3b existent sur la branche) : cette fiche s'appuie sur les **noms partagés** du fichier d'epic
(`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à la section « Dépendances » ce qu'elle attend
de chacune, pour que la validation le recontrôle. Plafond du solde : **3 issues** de dette des stories de l'epic (fichier
d'epic, § « Story de solde — plafond »). Story déjà découpée au kickoff (C-0-9) : elle ne se découpe pas davantage. Elle part
de `epic/tva-7-recu` **une fois les stories 87-1a à 87-5b fusionnées dans la branche**, et après la reprise des branches des
Epics 85 et 104. Choix et questions sous « Choix autonomes et questions produit » (C-6-k, Q-6-k), à reporter au registre
par l'orchestrateur. (Annoté à la validation P1 : les fiches 87-1a à 87-5b existent toutes sur la branche ; la fiche
est réalignée sur leur état du 2026-12-10 — noms, routes, codes, sections du manuel. Annoté à l'étape 0 du 2026-12-17 : les
Epics 104 (ex-TVA-4b, fiches `104-k`, branche `epic/104-comptabiliser`) et 85 sont repris dans la branche, leurs soldes
104-7 et 85-8b sont `done` ; les lignes de manuel et d'API citées au 2026-12-10 ont bougé avec ces reprises et se
recomptent à T4 et T5.)*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'epic ont laissée dans leur périmètre — au plus trois issues, choisies par une
méthode écrite et contrôlable —, relire d'un tenant le manuel FR et le contrat de l'API contre le code de l'epic, assembler
ses notes de version, et réaligner l'epic sur les interfaces finales des Epics 85 et 104**,
afin que **l'epic entre dans `main` sans dette connue qu'on ait pu corriger à bon compte, avec une seule voix dans sa
documentation, ses refus et ses notes de version prêtes pour la release, et sans nom ni route qui ne correspondent plus à ce
que les deux epics voisins ont fusionné**.

## Contexte

- **Ligne du fichier d'epic** : « dette des stories de l'epic (plafond ci-dessous) ; manuel et `docs/api-external.md` relus
  d'un tenant ; notes de version assemblées ; réalignement final sur les Epics 85 et 104 (noms, routes). Aucune
  migration. » Contrat de l'API **inchangé** par cette story (corrections de texte ; ajout éventuel d'un champ de `details`
  seulement).
- **Pas d'inventaire inventé.** La liste de la dette n'existe qu'à la fin des revues des neuf stories (constats LOW tracés
  « hors périmètre » dans leurs Change Log, issues proposées à l'orchestrateur, passes de revue de code). Cette fiche
  **ne nomme aucune issue** ; elle fixe la méthode de choix (AC-1 à AC-6) et son contrôle, que le développement applique à la
  liste réelle. Le plafond est un **maximum** : zéro, une, deux ou trois issues sont également valables si la liste ne
  contient rien qui satisfasse les critères (C-6-1) ; le solde ne fabrique pas de dette.
- **Issues « peu coûteuses » des modules touchés** (fichier d'epic) : aucune liste n'a été reçue au kickoff ; si
  l'orchestrateur en transmet une avant le développement, **une ou deux** entrées parmi les P3 et P4 des règlements, du
  rapprochement ou des écrans de TVA peuvent s'y ajouter ; elles **comptent dans le plafond de trois** (C-6-2) : un seul
  plafond, un seul contrôle.
- **Règle de dette du mainteneur** (`CLAUDE.md`, § *Priorités des défauts*, « Tarir la source, puis solder ») : un LOW de revue
  dans le périmètre d'une story se corrige **dans la story** (passe ciblée sur ce seul correctif) ; seul ce qui sort du
  périmètre s'ouvre en issue. La story de solde ne reprend que la dette que les stories n'ont **pas** absorbée et qui est
  restée tracée (issue proposée ou Change Log).
- **« On trace toujours »** : ce que le solde ne prend pas reste tracé (issue proposée à l'orchestrateur, jamais ouverte ni
  fermée par l'agent) ; aucune issue n'est fermée pour tenir un chiffre. **Cet epic ne ferme aucune issue** (colonne « Issues »
  du fichier d'epic : « — ») ; aucune PR ne porte de `closes` pour lui, sauf mention de l'orchestrateur.
- **Les documents de référence de cette relecture existent déjà en partie** : manuel `rapports-comptables.tex`
  (`\subsection{Paramètres TVA}` `:495`, `\subsection{Décompte TVA}` `:522`, concordance `:562`, concordance annuelle `:687`,
  puis les sections de l'Epic 104 : `sec:decompte-tva-comptabiliser` `:733`, `sec:decompte-tva-payer` `:761` — relevé du
  2026-12-17 ; le fichier a bougé avec les reprises, toutes ses lignes se recomptent à T4),
  `plan-comptable.tex:371-376`, `ecritures-comptables.tex:71-73` ; `docs/api-external.md` (lignes codées `:513-520`, assistant
  `:648`, table des codes `:3087` — relevés du 2026-12-10, à recompter à T5 ; « Les décomptes déposés » `:3049`, « La
  concordance annuelle » `:3295`, « Comptabiliser un décompte » `:3419`, « Référence de paiement et montant » `:3539`,
  relevés du 2026-12-17). Les fiches 87-1a (AC-15, AC-16) et 87-1b (AC-11) en réécrivent
  des passages ; ce solde vérifie qu'ils ne se contredisent pas.

## Acceptance Criteria

### A. Dette de l'epic — au plus trois issues, méthode et contrôle

1. **Relevé de la dette, écrit dans la fiche** (Dev Notes § « Registre de la dette de l'epic », à remplir et signer à T1) :
   l'ensemble **clos** des constats de l'epic qui ne sont ni résolus ni absorbés, établi par quatre lectures (une ligne par
   constat : source, texte, sévérité, priorité, module, état) — (a) les « Change Log » et « Dev Agent Record » des fiches
   87-1a à 87-5b (sections « hors périmètre », « dette », « reporté », questions produit restées ouvertes) ; (b) les rapports
   de passes de revue de code des neuf stories (fichiers de passe de `kesh-gate-logs/epic-tva/epic-87/`) ; (c) le fichier
   `issues-a-ouvrir.md` du dossier de l'epic, tenu par l'orchestrateur ; (d) les `TODO`/`FIXME` neufs :
   `git diff 75f6a73c5..HEAD -- crates frontend | grep -nE '^\+.*(TODO|FIXME|XXX)'` (`75f6a73c5` = tête de `epic/tva-4-depots`
   au kickoff, C-0-1) ; après la reprise des Epics 85 et 104, ce diff porte aussi leurs lignes : chaque occurrence
   est attribuée à son commit (`git log -S`), et seules celles d'un commit de l'Epic 87 entrent au relevé (critère (i)
   de l'AC-2), les autres étant listées en une ligne « hors epic ». **Inventorier les non-résolus, ne pas énumérer ce qui marche** (`CLAUDE.md`, § *Inventorier les sites
   non résolus*) ; le relevé comprend aussi les constats déjà devenus issues, par leur numéro.
2. **Critères d'éligibilité** (tous requis) : le constat (i) vient d'une story **de cet epic** (code, test, texte ou doc que
   l'epic a écrits ou modifiés) ; (ii) est **dans les modules de l'epic** (fichier d'epic, § « Fichiers communs ») ; (iii) se
   corrige **sans migration** (l'epic a la sienne, 87-5a, close) et sans route neuve ni changement de contrat de l'API ; (iv)
   tient dans **cette story** sans la faire dépasser cinq modules ni changer une règle métier (sinon, issue laissée ouverte) ;
   (v) est sans effet sur les comptes s'il n'est pas P1 — **un P1 d'epic ne se solde pas** : il se traite avant le tag, hors
   plafond, et se nomme à la rétrospective ; **les erreurs d'écriture de TVA en reçu (transfert, arrondi du dernier
   règlement, annulation) sont P1 par nature** (conception § 11, risque 6) et suivent cette voie, non celle du solde.
3. **Méthode de choix** (déterministe, écrite au Change Log avec la table complète) : classer les éligibles par (1) priorité
   (`P2` avant `P3` avant `P4`), (2) **effet visible pour l'utilisateur** d'abord (refus, texte, écran) avant dette de test,
   (3) coût estimé le plus bas, (4) numéro d'issue ou de constat le plus ancien. Retenir **les trois premiers** (au plus).
   Les autres restent tracés. Si une liste d'« issues peu coûteuses » a été transmise, elle entre dans le classement avec les
   mêmes critères.
4. **Contrôle du plafond** : le Change Log écrit, pour chaque entrée retenue, (a) sa ligne du relevé, (b) le critère
   d'éligibilité satisfait (i à v), (c) son rang, (d) le test qui rougit sans le correctif (« un patch vient avec son test »),
   (e) la mutation qui le prouve ; et la ligne **« retenues : N ≤ 3 »**. Contrôle mécanique : le nombre de numéros `C-6-<k>`
   de type « entrée retenue » du § Choix égale N, et N ≤ 3.
5. **Chaque entrée retenue est corrigée « tests d'abord »**, avec la passe ciblée de la règle du mainteneur (une lentille, sur
   ce seul correctif) ; un correctif qui touche la production rouvre la boucle de revue (`CLAUDE.md`, § *La passe ciblée*).
   La fiche **ne prescrit aucun correctif précis** : il vient de la liste réelle. Si à T1 aucune entrée ne satisfait les
   critères, la story se réduit aux volets B à D et le Change Log le dit (C-6-1).
6. **Ce qui n'est pas retenu est tracé** : une table « laissé ouvert » (constat, raison : non éligible ou hors plafond, issue
   proposée avec titre, label `bug` seulement si comportement faux visible, `technical-debt` ou `documentation` sinon,
   priorité). Aucune issue n'est ouverte ni fermée par l'agent.

### B. Documentation relue d'un tenant contre le code de l'epic

7. **Manuel FR relu** (`.tex` seulement, aucun PDF), contre le code et les catalogues fr-CH :
   `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — `\subsection{Paramètres TVA}`, le sous-chapitre des
   contre-prestations reçues (87-1b, `sec:recu-tva`), la transition (87-3b, `sec:recu-transition`), la concordance (`:562`,
   le paragraphe « Ce que la concordance ne lit pas », `:585`, réécrit par 87-3b ; lignes du 2026-12-17, à recompter à
   T4), l'échéancier (87-4, `sec:echeancier-tva`), les acomptes (87-5b, `sec:acomptes-tva`),
   **et la section de l'Epic 104 que 87-5a rend en partie fausse, `sec:decompte-tva-payer`** (`:761-777` au 2026-12-17) :
   le « montant calculé par Kesh » (pour l'initiale retenue d'une année annuelle avec acomptes payés, c'est le reste à
   payer ; pour un rectificatif, toujours le total de la période), le statut et l'échéance (jugés sur ce reste pour
   l'initiale retenue tant que le montant n'est pas confirmé : `Rien à payer` quand les acomptes couvrent l'impôt,
   échéance d'un remboursement quand ils l'excèdent ; sur le montant confirmé ensuite, 87-5a AC-10) — la section dit ce cas ou renvoie à `sec:acomptes-tva`, sans se contredire avec elle ;
   `plan-comptable.tex` (rôles différés, 87-1a) ; `ecritures-comptables.tex` (phrase de `:71-73` sur la saisie manuelle en
   reçu, 87-1b) ; `facturation.tex`, `factures-fournisseurs-et-paiements.tex` (mention et règlements en reçu) ;
   `reconciliation-bancaire.tex` (transfert au rapprochement ; proposition d'acompte) ; `import-bancaire.tex` ;
   `administration/securite.tex` (rôles des routes neuves) ; `administration/sauvegarde-et-restauration.tex` (la table
   `vat_instalments` au `.keshbackup`) ; `administration/conformite-legale-suisse.tex`. **Une seule voix** : mêmes noms
   d'écrans et de boutons que l'interface (lus dans les catalogues, jamais retapés de mémoire), mêmes codes de refus que
   `errors.rs`, mêmes délais que le droit (60 jours, art. 71 et 86 LTVA ; acomptes art. 86a ; intérêt moratoire **non calculé**
   par Kesh, art. 87), aucune phrase d'une story contredite par une autre ; chaque énoncé du manuel se vérifie par un test ou
   une ligne de code citée au Change Log. `grep -nF` de contrôle : `version ultérieure`, `pas encore pris en charge`,
   `Ni les comptes de TVA différée`, **et `contre-prestations reçues`** (les phrases que le reçu rend fausses ne portent
   pas toutes les trois premières chaînes : `rapports-comptables.tex:529` « période indisponible » et `:561` concordance
   n'en contiennent aucune) — chaque occurrence restante attribuée (vraie, ou corrigée) ; au 2026-12-10, celles
   qui touchent l'epic sont `plan-comptable.tex:374` (87-1a), `ecritures-comptables.tex:556`, `:639`, `:644` (87-1b, qui les
   réécrit : AC-11 de 87-1b), `rapports-comptables.tex:529`, `:561`, `:579` (87-3a, 87-3b), `docs/api-external.md:3087` (87-1a, AC-15 : texte de `VAT_ROLE_DEFERRED_NOT_SUPPORTED`), `import-bancaire.tex:665` (87-2a et 87-2b : l'écriture du paiement en reçu porte le transfert
   à la date du paiement) et `ecritures-comptables.tex:71` (87-1b, D-2) ; le grep de `contre-prestations reçues` rend en outre, au 2026-12-10, `ecritures-comptables.tex:555` et `:643` (même
   bloc que `:556` et `:644`, 87-1b), `plan-comptable.tex:72`, `:371`, `:373` (même paragraphe que `:374`, 87-1a),
   `docs/api-external.md:518` et `:648` (réécrits par 87-1a et 87-3a, plus bas) et `:1812`, `:1936`, `:2464`, `:3115`
   (Epics 81 et 82, à attribuer à T4 : vrais, ou à corriger) — **la relecture contrôle que chaque réécriture a eu lieu** (reprise 88-4 P1 : `ecritures-comptables.tex:639`
   et `api-external.md:3087`) ; les autres (mot de passe, MCP, signature qualifiée,
   tableau de bord, import bancaire, annexes…) sont hors epic et se listent en une ligne. Écarts listés au Change Log
   (fichier, phrase avant et après en une ligne).
   **Décisions du mainteneur du 2026-12-10** (registre C-0-15, C-0-16), appliquées à la relecture : (1) **les taux
   s'écrivent « 8,1 % »** (virgule décimale) dans les chapitres relus ; relevé par
   `grep -nE "[0-9]\.[0-9]+~?\\?%" docs/manual/fr/chapitres/utilisateur/*.tex` — au 2026-12-10, quatre sites (les soldes
   104-7 et 85-8b, `done`, en ont déjà corrigé : `rapports-comptables.tex` porte « 8,1~\% » au 2026-12-17) :
   `ecritures-comptables.tex:101` (« 8.1\% »), `rapports-comptables.tex:535` (« 8.1\%, 3.8\%, 2.6\% »), `:847`
   (« 7.7\%, 3.7\% et 2.5\% ») et `carnet-d-adresses.tex:94` (« 0\%, 2.6\%, 3.8\%, 8.1\% », hors des chapitres relus ici) —,
   corrigé aux sites des chapitres relus (le grep fait foi, non cette liste), le reste tracé au Change Log ; la même correction était due par les
   soldes 104-7 (son AC-7) et 85-8b, faits : cette relecture, arrivée après eux, garde leurs corrections ; (2) **le manuel décrit chaque écran de l'epic
   dans son conteneur réel** — panneau de la page pour un formulaire de quatre champs ou plus (saisie d'un acompte, 87-5b),
   dialogue pour une simple confirmation (transition, suppression d'un acompte), page entière pour une fiche à historique —
   tel que 87-1b, 87-3b, 87-4 et 87-5b l'ont livré (dont **le formulaire d'année des Paramètres TVA, huit champs, passé
   dans un panneau de la page par 87-1b AC-3 bis**, et le panneau de transition de 87-3b, aperçu dans la page) ; jamais une « fenêtre » là où l'écran a un panneau.
8. **Six pièges de cohérence à contrôler nommément**, une ligne du Change Log chacun : (a) **le mode se lit à la date de la
   pièce** (C-0-6) — une facture validée en convenu reste en convenu à son règlement en reçu (et l'inverse), la transition
   réglant les pièces ouvertes ; (b) **l'arrondi du prorata se règle au dernier règlement** (le solde différé revient à
   zéro) ; (c) **un code sans impôt** reclasse la base réglée sur le compte de la base (C-0-4) — le manuel ne promet pas une
   ligne de TVA qui n'existe pas ; (d) **une écriture de caisse ou de banque** reste en rôles ordinaires ; (e) **l'échéancier
   signale, ne calcule pas** l'intérêt moratoire, et le seuil de libération **avertit sans refuser** (Q-0-3) ; (f) **un
   acompte trop bas avertit sans bloquer** (Q-0-4 : 50 %, 35 % en TDFN).
9. **`docs/api-external.md` relu d'un tenant** contre `crates/kesh-api/src/lib.rs` (routes et rôles), `errors.rs` (codes,
   `details`, gabarits), `audit_labels.rs` et les sérialisations. **Ensemble clos des sites de contrat de l'epic** (relevé
   dans les fiches au 2026-12-10, recontrôlé au code à T5 ; un site trouvé au code et absent de cette liste s'y ajoute au
   Change Log) :
   - **routes neuves** : `GET /api/v1/vat-calendar?year=` (87-4) ; `GET` et `POST /api/v1/vat-transitions/{year}`
     (87-3a) ; `GET /api/v1/vat-instalments?year=`, `POST /api/v1/vat-instalments`, `PUT`/`DELETE
     /api/v1/vat-instalments/{id}` (87-5a) ;
   - **routes existantes modifiées** : `GET /api/v1/vat-settings` (`deferredAccounts`, 87-1a AC-11) ; validation d'une
     facture client, d'un avoir et d'une facture fournisseur (rôles différés, 87-1a) ; écritures de règlement et de
     paiement de tous les chemins (lignes de transfert, 87-2a, 87-2b) ; `POST /api/v1/supplier-invoices/{id}/cancel`
     (87-2b AC-9) ; dévalidation, avoir et annulation d'une pièce transitionnée (87-3a AC-11) ;
     `GET /api/v1/vat-periods/{year}/{period}/concordance` (bloc `deferredAccounts`, 87-3a AC-13) ; formulaire, liste des
     périodes, XML et dépôt d'une année en reçu **en méthode effective** (levée de `ConsiderationNotServed` pour la
     méthode effective seulement, 87-3a AC-19, C-0-10 ; la TDFN et le taux forfaitaire en reçu restent refusés) ;
     `GET /api/v1/vat-transitions/{year}` rend `reason = method_not_served` (valeur neuve d'une route neuve, 87-3a,
     C-3a-18) pour une TDFN, un taux forfaitaire ou un changement de méthode, et le `POST` les refuse
     (`400 VAT_TRANSITION_NOT_APPLICABLE`) ;
     `GET /api/v1/vat-returns/{id}` (champ `instalments` ; pour l'initiale retenue d'une année `yearly` avec acomptes
     payés, `computedAmountDue` devenu le reste à payer **et `paymentDueDate`, `paymentStatus`, `interestFrom` jugés sur ce
     reste** tant que le montant n'est pas confirmé, 87-5a AC-10, AC-21) ; `GET /api/v1/vat-returns` (le `computedAmountDue` de la même version ; un rectificatif
     garde le total de sa période, C-5a-21) ; `GET /api/v1/vat-returns/{id}/payment/proposal` (`comparison.computedAmountDue`)
     et `PUT /api/v1/vat-returns/{id}/payment` (`VAT_AMOUNT_DUE_DIFFERS`, trace `vat_return.payment_set` et sa clé
     `instalments_paid`) ; proposition et acceptation `vat_liability` du rapprochement, cible `kind: "vat_instalment"`
     (104-4, 87-5a ; champs, refus per-proposal en `failed[]`, pattern batch ; les codes de l'Epic 104 communs à toute cible,
     `VAT_LIABILITY_NO_LONGER_MATCHES` (`details.target`), `VAT_SETTLEMENT_ACCOUNT_MISSING` et
     `RECONCILIATION_TRANSACTION_NOT_DEBIT`, sont désormais rendus aussi pour la cible `vat_instalment`, 87-5b) ;
   - **refus** (avec `details`) : `400 VAT_DEFERRED_ACCOUNT_MISSING`, `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (87-1a) ;
     `409 VAT_DEFERRED_BALANCE_INCONSISTENT` (87-2a, `details.vatCode` et la pièce) ;
     `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (87-2b) ; `400 VAT_TRANSITION_NOT_APPLICABLE`,
     `409 VAT_TRANSITION_NOT_YET_DUE`, `409 VAT_TRANSITION_PROPOSAL_CHANGED`, `409 VAT_TRANSITION_ALREADY_POSTED`,
     `409 VAT_TRANSITION_POSTED_FOR_PIECE` (87-3a) ; `404 VAT_INSTALMENT_NOT_FOUND`, `409 VAT_INSTALMENT_PAID`,
     `409 VAT_INSTALMENT_SEQUENCE_TAKEN`, et `400 VAT_RF_REFERENCE_INVALID`, `409 OPTIMISTIC_LOCK_CONFLICT` réemployés
     (87-5a) ; `409 VAT_FORM_UNAVAILABLE` avec `reason = consideration_not_served` **n'est plus rendu en méthode
     effective ; il reste rendu pour la TDFN et le taux forfaitaire en reçu** (87-3a AC-19) ;
     `VAT_DOCUMENT_NOT_CODED` avec `details.reason = "received"` **n'est plus rendu** à la validation d'une pièce en reçu
     **en méthode effective** ; la variante reste au contrat, rendue pour la TDFN et le taux forfaitaire en reçu après
     l'intégration de 86-4a (`Received { au_taux_net }`, décision du 2026-12-17 ; 87-1a AC-8, 87-1b AC-7) ; **refus existants désormais atteignables par un règlement, un paiement ou leur annulation en reçu** (un
     règlement en convenu n'a pas de ligne codée et passe : ce sont des changements de contrat de l'écriture de règlement,
     87-2a, chemins S1 à S4 ; 87-2b) : `409 VAT_PERIOD_FILED`, `ACCOUNT_FROZEN` (compte différé ou de TVA),
     `400 VAT_CODE_NOT_REGISTERED` et `400 VAT_TAX_LINE_NOT_ALLOWED` (angles morts A-1 et A-2 de 87-2a, repris par 87-2b),
     `400 CONFIGURATION_REQUIRED` et `DESIGNATED_ACCOUNT_WRONG_TYPE` (compte de TVA due ou d'impôt préalable absent, archivé
     ou retypé ; `failed[]` au rapprochement, `GroupRefusal` au règlement groupé) ; `400 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`
     (compte de TVA due égal au compte débiteurs, côté client, 87-2a ; côté fournisseur, 87-2b : compte créanciers retypé après la
     validation, puis désigné comme compte d'impôt préalable, et compte de TVA due d'une acquisition égal au compte créanciers,
     sans retypage, C-2b-11 ; `details.role` prend ses valeurs en snake_case : `vat_recoverable` (87-2b, `claim: payable`) et
     `vat_payable`, **valeur neuve du contrat** recréée par l'epic — l'Epic 85 l'avait retirée ; valeurs actuelles
     (`SettlementAccountRole::as_str`, `kesh-db/src/errors.rs:3543-3551`, toutes citées par `docs/api-external.md`) :
     `counterparty`, `rounding`, `write_off_nature`, `dunning_fee_income` —, avec `claim: receivable` (87-2a, clé
     `error-settlement-vat-payable-account-is-receivable`) et `claim: payable` (87-2b, compte de TVA due d'une acquisition,
     clé `error-settlement-vat-payable-account-is-payable`) ; reprise du groupe 87-2b/87-3a/87-3b, `dcbeb069c`) ; `INACTIVE_OR_INVALID_ACCOUNTS` (compte différé archivé à la
     création de l'écriture, 87-2a AC-10) ; et, **hors règlement**, à l'émission de l'avoir, `ACCOUNT_ARCHIVED` (compte de TVA due des réglages archivé,
     refus de l'**avoir** d'une vente en reçu, lecture que 87-1a rétablit pour ce seul cas) ; à la validation, **sens nouveau** de
     `400 VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` et `VAT_TAX_LINE_JURISDICTION_MISMATCH` pour une ligne `tax_deferred` (87-1a
     AC-2) ;
   - **avertissements** (jamais des refus) : `VAT_CALENDAR_YEAR_NOT_SET`, `VAT_CALENDAR_PERIODICITY_ASSUMED`,
     `VAT_CALENDAR_DUE_DATE_UNCONFIRMED`, `VAT_CALENDAR_THRESHOLD_REACHED`, `VAT_CALENDAR_BELOW_THRESHOLD` (87-4) ;
     `VAT_INSTALMENT_BELOW_MINIMUM`, `VAT_INSTALMENT_SEQUENCE_UNEXPECTED`, `VAT_INSTALMENT_DUE_DATE_UNEXPECTED`,
     `VAT_INSTALMENT_YEAR_NOT_YEARLY`, `VAT_INSTALMENTS_TOO_LOW` (87-5a) ; `TRANSITION_ENTRIES_NOT_PROPOSED` restreint au
     changement de méthode (87-3a AC-14) ; **sens changé** de `VAT_AMOUNT_DUE_DIFFERS` (notice de l'Epic 104, 104-3) : le montant
     confirmé d'une année annuelle avec acomptes payés se compare au reste à payer (87-5a, `computedAmountDue`) ;
   - **audit** : `vat_transition.posted` (87-3a) ; `vat_instalment.created|updated|deleted|paid|payment_cancelled`
     (87-5a) ; détail du transfert dans les actions existantes (`invoice.paid`, `invoice.partially_settled`,
     `supplier_invoice.paid` avec `vatTransfer`, `reconciliation.accepted` avec `vat_transfer`, et `invoice.written_off` pour
     l'escompte et la perte, 87-2a AC-13 ; 87-2a, 87-2b). **Le tableau des droits** de `docs/api-external.md` (lignes
     ajoutées par 87-4 AC-18, 87-5a AC-19 et 87-3a AC-15) est relu contre la table de l'AC-14, ligne à ligne.
   Chaque route y a son rôle (lecture : tous les rôles et clés `read` ; écriture : Comptable et Administrateur, clés
   `read-write`, `403 API_KEY_READ_ONLY` sinon ; table de l'AC-14). **Les passages que le reçu rend faux** : la phrase du
   mode reçu de l'assistant de TVA (`:648`, « saisissez l'achat ou la vente à la date du paiement »), le texte de
   `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (`:518`, `:3087`), et les sections (titres lus au 2026-12-10) « Valider une
   facture » (`:878`, `:882`), « Émettre un avoir — refus de compte » (`:1031`), « Le cycle d'une facture fournisseur »
   (`:1045`), « Annuler une facture fournisseur » (`:1111`), « Enregistrer un règlement » (`:941`), « Lister et annuler les
   règlements d'une facture » (`:962`), « Annuler le règlement d'une facture fournisseur » (`:1081`), « Lots de paiement »
   (`:1093`), « Régler plusieurs factures par une transaction » (`:1265`), « Rattacher une transaction à un règlement déjà
   enregistré » (`:1389`), « Les décomptes déposés » (`:3049` au 2026-12-17) et « La concordance annuelle » (`:3295` au
   2026-12-17) ; mention
   « *(depuis la release de l'Epic 87.)* » sur chaque ajout. **Et les sections de paiement de l'Epic 104 que 87-5a rend en
   partie fausses** (relevé du 2026-12-17) : le paragraphe « Échéance et statut du paiement » des décomptes déposés (le
   montant qui fixe l'échéance et le statut est, pour l'initiale retenue, le reste à payer), « Référence de paiement et
   montant » (`VAT_AMOUNT_DUE_DIFFERS` et le montant de comparaison, `basis: "return"`, comparé au reste pour l'initiale
   retenue ; `computedAmountDue` de la proposition) et la limite de « Comptabiliser un décompte » (« l'écriture porte
   l'impôt déclaré, non le reste à payer après acomptes », `:3536-3537` : vraie, à garder, et à relier au reste à payer du
   détail). Les termes qui doivent s'accorder dans les deux documents :
   *différé*, *transfert*, *transition*, *acompte*. Écarts listés au Change Log.
10. **Gardes de cohérence** : `crates/kesh-api/tests/textes_coherents.rs` (G19 : URL de dépôt au tag de la release, G28 : tables
    de `vat-settings-labels.ts`) et `dates_recues_garde.rs` restent verts ; toute phrase du manuel qui cite une clé i18n ou un
    nom d'écran est contrôlée par `grep -nF` contre les quatre catalogues, la liste des occurrences est au Change Log.

### C. Notes de version et réalignement

11. **Notes de version de l'epic assemblées** dans `_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`
    § « Notes de version » depuis les sections « Notes de version » des fiches 87-1a à 87-5b (et la section de celle-ci,
    s'il y a des entrées corrigées), **dédoublonnées**, en une seule voix, rangées *Ajouté / Modifié / Corrigé / Sécurité* ;
    **en tête, dans cet ordre** : ⚠️ sauvegarde complète avant la mise à jour (la migration `20261219000001_vat_instalments`,
    DDL seul, non breaking : `kesh_version_min_required` inchangé ; le retour passe par la sauvegarde, `CLAUDE.md` § *Migration
    breaking policy* P1) ; ⚠️ **changement de contrat de l'API pour les années réglées en contre-prestations reçues**
    (l'écriture d'une facture client, d'un avoir et d'une facture fournisseur validés, et celle d'un règlement ou d'un paiement ;
    refus `VAT_DEFERRED_ACCOUNT_*`, `VAT_DEFERRED_BALANCE_INCONSISTENT`, `SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` ; refus
    déjà connus qu'un règlement, un paiement ou leur annulation peut désormais rendre — `VAT_PERIOD_FILED`,
    `ACCOUNT_FROZEN`, `VAT_CODE_NOT_REGISTERED`, `VAT_TAX_LINE_NOT_ALLOWED`, `CONFIGURATION_REQUIRED`,
    `DESIGNATED_ACCOUNT_WRONG_TYPE`, `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (valeurs neuves `vat_recoverable` et `vat_payable` de `details.role`, avec
    `claim` `receivable` ou `payable`),
    `INACTIVE_OR_INVALID_ACCOUNTS` (compte différé archivé) — liste complète à l'AC-9 ; et, pour l'avoir d'une vente en reçu,
    `ACCOUNT_ARCHIVED` ; par ailleurs, le formulaire, le XML et le dépôt servent désormais une année en reçu en méthode effective, `VAT_FORM_UNAVAILABLE` avec
    `reason = consideration_not_served` n'étant plus rendu en méthode effective ; il reste rendu pour la TDFN et le
    taux forfaitaire en reçu) — **aucune écriture ne change en convenu** (le cas de toutes les
    sociétés à la mise à jour) ; ⚠️ **les changements de contrat qui ne dépendent pas du mode**, nommés tels quels et non
    couverts par la phrase précédente : `computedAmountDue` du décompte initial d'une année annuelle dont des acomptes sont
    payés devient le reste à payer, **son échéance et son statut de paiement (`paymentDueDate`, `paymentStatus`,
    `interestFrom`, tant que le montant à payer n'est pas confirmé) et le `computedAmountDue` de la proposition se jugent
    sur ce reste**, et la notice
    `VAT_AMOUNT_DUE_DIFFERS` se compare à ce reste (87-5a, en convenu comme en reçu ; un rectificatif garde le total de sa
    période) ; `409 VAT_TRANSITION_POSTED_FOR_PIECE` sur l'avoir, la
    dévalidation et l'annulation d'une pièce transitionnée ; `TRANSITION_ENTRIES_NOT_PROPOSED` plus émis pour un changement
    de mode (87-3a) ; routes neuves ; limites : la TDFN et le taux forfaitaire en reçu restent refusés (`VAT_FORM_UNAVAILABLE`,
    `consideration_not_served`), les transitions de méthode (art. 79, 81 et 107 OTVA) sont l'affaire d'un epic dédié,
    l'intérêt moratoire n'est pas calculé. Les notes retiennent aussi la **modification de l'écran** de 87-1b (création et modification d'une année des Paramètres TVA
    dans un panneau de la page, non plus dans une fenêtre). Les notes s'adressent à l'utilisateur : les renvois internes des fiches (« porté par 87-1a et
    87-2 », numéros de story) en sont retirés, et un même fait dit deux fois de deux façons ne garde qu'une voix — le compte
    différé est « le compte actif, imputable, de juridiction suisse qui porte le rôle » (C-0-3), que la note de 87-1a dit
    « en CHF ». Le `CHANGELOG.md` n'est **pas** écrit (assemblé à la release).
12. **Réalignement final sur l'Epic 85** (relu au code de la branche après la reprise) : noms de la fonction de génération des
    lignes codées où 87-1a branche `appliquer_mode_recu_aux_lignes` (87-1a AC-4) ; ventilation des soldes par code
    (`write_off_vat`, forme additive `write_off_vat_shares` de 85-5, C-5-3 de l'Epic 85) consommée par 87-2a ; accesseur
    `vat_account_for_transfer(…, DesignatedRole)` posé par 87-2a (C-2a-11) à la place de `vat_payable_account_for_write`,
    supprimé par 85-1 — aucune occurrence de l'ancien nom ne reste au code ni dans un doc-comment (`grep -rn vat_payable_account_for_write
    crates/`, relevé au 2026-12-10, avant 85-1 : six occurrences dans `crates/` — `errors.rs:2062`, `company_invoice_settings.rs:899` (définition) et `:1201`,
    `invoice_settlements_write.rs:609` (doc-comment) et `:784` (**appel de production**, chemin de règlement de 87-2a),
    `invoice_write_off.rs:1498` (doc-comment de test)) ; `vat_code_id`, `prices_include_vat` des
    documents ; compte de TVA relu par l'avoir sur l'écriture de vente (85-1) — **en reçu, l'avoir d'une facture non réglée
    relit le compte différé** ; fin de l'émission de `VAT_DOCUMENT_NOT_CODED` avec `reason: "received"` en méthode
    effective, la variante et son texte d'écran **gardés et reformulés** pour la TDFN et le taux forfaitaire en reçu
    (87-1b AC-7, alignement sur 86-4a) ; numérotation des stories : le fichier d'epic est déjà réaligné (C-0-11 : 85-1, 85-2, 85-3, 85-4a,
    85-5, 85-7a) ; les fiches de l'Epic 85 sont 85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5 (diminutions codées, `write_off_vat`),
    85-6, 85-6b (découpée en 85-6b1, autoliquidation côté serveur, et 85-6b2, écran), 85-7a, 85-7b, 85-8a (découpée en
    85-8a1, code d'achat sur une vente, et 85-8a2, rappel et méthode) et le solde 85-8b (`done` ; la fiche 85-8 reste
    `ready-for-dev` sans être le solde) ; reste à recontrôler par `grep -rnE '85-4[^ab]' _bmad-output/implementation-artifacts/87-*.md`
    (au 2026-12-10 : la mention « le fichier d'epic dit 85-4 », devenue périmée, de 87-2a `:8` et `:499`). Un écart se corrige
    dans la fiche ou le code **de l'epic 87** ; un écart côté Epic 85 se trace en issue proposée (on ne touche pas à leur
    branche). **Transitions de méthode hors epic** (décision de l'orchestrateur du 2026-12-17, fichier d'epic § « Hors
    epic ») : contrôler que le reçu n'est servi qu'en méthode effective (87-3a AC-3, AC-19 : la TDFN et le taux forfaitaire
    en reçu gardent `ConsiderationNotServed`), que le point d'entrée de la transition de méthode s'appelle
    `transition_de_methode` et la raison de contrat `method_not_served` (87-3a C-3a-18, ex-`transition_art_107` et
    ex-`net_tax_rate_epic_86`), et **qu'aucun nom de fonction, de type, de module ni aucune valeur de contrat de l'Epic 87
    ne porte un numéro d'epic** : `grep -rnE 'epic_?[0-9]{2,3}|art_107' crates/ frontend/src --include=*.rs --include=*.ts
    --include=*.svelte` restreint aux identifiants et chaînes de contrat (les doc-comments qui citent « Story 87-x » ou
    « Epic 104 » sont admis), chaque occurrence attribuée au Change Log ; aucune phrase du manuel, de l'API ni des notes
    de version ne renvoie la TDFN en reçu ou l'art. 107 à l'Epic 86.
13. **Réalignement final sur l'Epic 104** : proposition `vat_liability` (cible « acompte », 104-4), compte de décompte
    (`VatSettlement`), écran du décompte et reste à payer (104-5, 87-5b), `payment_entry_id` ; noms de routes et de refus ;
    **un seul calcul** de l'échéance et du statut de paiement, contrôlé là où vivent les règles **et** leurs compositions
    (C-0-12) : `vat_payment::{echeance_du_paiement, statut_du_paiement, montant_de_comparaison}` (kesh-core, 104-3) ;
    `paiement_tva::{comparaison_de, echeance_et_statut, paiement_de_la_version, montant_utilise}` (kesh-api ;
    `paiement_de_la_version` extraite par 87-4, C-4-22) — aucune seconde fonction dans `vat_calendar.rs`, dans
    `echeancier_tva.rs`, dans les acomptes (`vat_instalments.rs`, `acomptes_tva.rs`) ni dans `depots_tva.rs`, relevé par
    `grep -rn "echeance_du_paiement(\|statut_du_paiement(\|montant_de_comparaison(\|comparaison_de(\|echeance_et_statut(" crates/`
    (chaque appel attribué : définition, composition unique, ou appelant inscrit au tableau de 87-5a AC-10) ; côté écran,
    **un seul `switch` sur `target.kind`**, celui de `vatLiabilityPhrases` (et `vatLiabilityTargetLabel`) dans
    `reconciliation/vat-liability-label.ts` posé par 104-6, 87-5b n'y ajoutant que le cas `vat_instalment` (C-0-14 ; garde
    T-8 de 87-5b) — précisément **deux** `switch` sur `target.kind`, `vatLiabilityTargetLabel` et `vatLiabilityPhrases`,
    dans ce seul module —, relevé par `grep -rn "target.kind\|'vat_instalment'\|'vat_return'"
    frontend/src/lib/features/reconciliation --exclude='*.test.ts'` ; chaque occurrence attribuée : les deux `switch`, la
    lecture `v?.target.kind` du bras neutre et `sameVatLiabilityTarget` (égalité d'identité, 87-5b AC-6) dans le module,
    l'attribut de test `data-target-kind` de `ReconciliationProposals.svelte` (non une comparaison) — hors ce module, aucun
    choix par cible ; les libellés et tons de statut de paiement et les phrases du retard sont ceux
    de l'Epic 104 (`vatReturnPaymentStatusLabel`, `vatPaymentStatusTone`, `vat-returns-payment-overdue-*` par la fonction
    `vatPaymentOverduePhrase`, 87-5b C-5b-13), une seule définition réemployée par 87-4 et 87-5b ;
    **ordre des migrations** par horodatage : `20261214000001_vat_documents` (Epic 85),
    `20261215000001_vat_return_payment` (Epic 104), `20261217000001_invoice_reverse_charge` (Epic 85),
    `20261218000001_vat_activities` (Epic 86, antérieure), `20261219000001_vat_instalments` (87-5a, la dernière ; nom
    décidé le 2026-12-17) — l'ordre se contrôle par une montée sur une base peuplée par la dernière image publiée
    (recette de montée) ; compteurs recomptés **depuis la source** : `ls crates/kesh-db/migrations/*.sql | wc -l`,
    `docs/migrations-idempotence-audit.md` (en-tête, ligne « Total », trois partitions), squash `test-schema/`,
    `migrations.sha384`, inventaire du `.keshbackup` ; un écart se corrige à la fusion, **jamais** en modifiant une migration
    déjà appliquée (P8).

### D. Transverses

14. **Inventaire RBAC, multi-société et audit de l'epic**, table à compléter à T1 depuis `lib.rs`, `audit_labels.rs`,
    `admin_pat_denied_e2e.rs` et les fiches : une ligne par route de l'AC-9, avec (rôle de lecture, rôle d'écriture,
    scoping `company_id` par le dépôt, test d'isolation de société, action d'audit, ouverture aux clés d'API). Une ligne sans
    test d'isolation est un constat tracé (issue proposée, ou entrée du solde si elle satisfait les critères). Toute action
    d'audit de l'epic existe au registre `audit_labels.rs` et dans les quatre catalogues.
15. **i18n et compteurs** : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** par la garde, non additionné
    (valeur au kickoff : 5173 ; les neuf stories l'ont relevée) ; parité des quatre catalogues verte ; lint de propriété vert.
16. **Gates** : cette story touche surtout de la documentation ; si une entrée retenue touche du code, elle suit le gate de
    ce code ; **gate complet au dernier commit de code de l'epic** : `scripts/gate-ci.sh` (obligatoire à la fin de l'epic,
    `scripts/test-fast.sh --ci` restant le gate d'itération)
    (la CI lance `cargo test`, non nextest), `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`,
    `npm run build`, **E2E complet** (7 échecs attendus de la KF-029, `docs/testing.md`) ; chiffres déclarés tels qu'ils ont
    tourné. Jamais « rejoué au push ».

## Tasks / Subtasks

- [ ] **T0 — Étape 0 : dépendances lues au code** (§ Dépendances, D-1 à D-8), lignes citées au Change Log ; arrêt et « À
  reprendre de 87-x » si une fiche ou une fusion manque.
- [ ] **T1 — Relevé de la dette (AC-1)** : remplir la table du § Registre, classer (AC-3), signer ; compléter la table
  RBAC (AC-14).
- [ ] **T2 — Tests d'abord pour chaque entrée retenue (AC-4, AC-5)**, mutation rouge puis rétablie.
- [ ] **T3 — Corriger les entrées retenues**, passe ciblée (une lentille) sur chacune.
- [ ] **T4 — Manuel FR relu (AC-7, AC-8, AC-10)**, écarts listés.
- [ ] **T5 — `docs/api-external.md` relu (AC-9)**, écarts listés.
- [ ] **T6 — Notes de version (AC-11)** dans le fichier d'epic.
- [ ] **T7 — Réalignements (AC-12, AC-13)** et compteurs recomptés (AC-15).
- [ ] **T8 — Gates (AC-16)** au dernier commit de code.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

- **Pour chaque entrée retenue** : un test qui rougit sans le correctif (AC-4 d) ; la fiche n'en nomme aucun avant le relevé.
- **Contrôle mécanique du plafond** : un décompte écrit au Change Log (`retenues : N ≤ 3`), comparé au nombre d'entrées
  `C-6-<k>` de type « retenue ».
- **Gardes existantes** : `textes_coherents` (G19, G28), `dates_recues_garde`, parité des catalogues, `i18n-keys.test.ts`,
  `test_schema_guard` et les tests de migration restent verts (aucune migration ici : ils le disent).
- **Contrôle documentaire** (scripté une fois, lu à la main) : `grep -rnF` des quatre chaînes de l'AC-7 sur `docs/manual/fr/` et
  `docs/api-external.md`, résultat au Change Log.

## Mutations prescrites

Une mutation par entrée retenue (AC-4 e) ; aucune prescrite d'avance. Pour le volet B : une phrase du manuel qui cite un
code de refus est faussée à la main (code inexistant) et le contrôle documentaire de l'AC-7 doit la relever, puis elle est
rétablie (preuve que le contrôle ne passe pas à vide).

## Dev Notes

### Registre de la dette de l'epic (à remplir et signer à T1)

| # | Source | Constat | Sévérité | Priorité | Module | État (issue n°, absorbé, ouvert) | Éligible (i–v) | Rang |
|---|---|---|---|---|---|---|---|---|
| — | *à relever* | | | | | | | |

Table « laissé ouvert » (AC-6) : même colonnes + raison + titre d'issue proposé + label.

### Inventaire RBAC / multi-société / audit (AC-14, à compléter à T1)

| Route | Lecture | Écriture | Scoping société | Test d'isolation | Audit | Clés d'API |
|---|---|---|---|---|---|---|
| `GET /vat-calendar?year=` (87-4) | tous (`EXIGENCE_LIRE_ECHEANCIER`, `Consultation`, C-4-16) | — | | | — (lecture sans trace) | `read` ; aucun outil MCP |
| `GET /vat-transitions/{year}` (87-3a AC-6 ; `reason = method_not_served` pour une TDFN, un taux forfaitaire ou un changement de méthode, C-3a-18) | tous | — | | | — | `read` |
| `POST /vat-transitions/{year}` (87-3a AC-7, AC-18) | — | Comptable, Administrateur | | | `vat_transition.posted` (acteur clé compris) | `read-write` |
| `GET /vat-instalments?year=` (87-5a AC-7) | tous (`EXIGENCE_LIRE_ACOMPTES`, `Consultation`) | — | | | — (lecture sans trace) | `read` ; aucun outil MCP |
| `POST /vat-instalments` (87-5a AC-8) | — | Comptable, Administrateur (`EXIGENCE_SAISIR_ACOMPTES`, C-5a-12) | | | `vat_instalment.created` | `read-write` |
| `PUT`, `DELETE /vat-instalments/{id}` (87-5a) | — | Comptable, Administrateur (`EXIGENCE_SAISIR_ACOMPTES`) | | | `.updated`, `.deleted` | `read-write` |
| cible `vat_instalment` de `vat_liability` (104-4, 87-5a) | rôles du rapprochement | rôles du rapprochement | | | `vat_instalment.paid`, `.payment_cancelled` ; `reconciliation.accepted`, `.cancelled` | celles du rapprochement |
| `GET /vat-settings` : `deferredAccounts` (87-1a AC-11) | tous | — | | | — | `read` |
| `GET /vat-periods/{year}/{period}/concordance` : `deferredAccounts` (87-3a AC-13) | inchangée | — | | | — | inchangée |
| `GET /vat-returns/{id}` : `instalments` (87-5a) | inchangée | — | | | — | inchangée |
| `GET /vat-returns` (liste) : `computedAmountDue` de l'initiale retenue (87-5a AC-10, C-5a-21) | inchangée | — | | | — | inchangée |
| `GET /vat-returns/{id}/payment/proposal` : `comparison.computedAmountDue` (87-5a AC-10) | inchangée | — | | | — | inchangée |
| `PUT /vat-returns/{id}/payment` : comparaison au reste, `VAT_AMOUNT_DUE_DIFFERS` (87-5a AC-10) | — | inchangée (Epic 104) | | | `vat_return.payment_set`, clé `instalments_paid` | inchangée |

*(Rôles relevés dans les fiches au 2026-12-10, validation P1 ; à confirmer au code à T1 — colonnes « Scoping » et « Test
d'isolation » à remplir depuis le code et les tests.)*

### Ce qui est déjà acquis (ne pas refaire)

- Gels de l'Epic 88 et de l'Epic 84 : les chemins de règlement passent par `create_in_tx` ; l'inventaire fermé des sites de
  règlement est tenu par 87-2a et 87-2b : cette story **recontrôle** leur table (aucun site ajouté au code depuis, `grep -rn
  "create_in_tx\|settle_" crates/kesh-db/src/repositories/` relevé) sans la refaire.
- La fiche 87-6 ne crée ni route, ni migration, ni clé i18n sauf celles que porterait une entrée retenue.

### Sécurité, RBAC, multi-société

Aucune route neuve par cette story ; la table de l'AC-14 est un contrôle, non un changement. Toute entrée retenue qui touche
une lecture ou une écriture de données vérifie son scoping par société et le teste.

### Pas de dérogation à la règle de splitting

Volets : dette (au plus trois entrées, chacune dans le périmètre de son module), relecture de documentation, notes de
version, réalignement : aucune ne dépasse cinq modules ; la dette retenue suit la règle (iv) de l'AC-2.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 87-1a** (lue) : `deferredAccounts` sur `GET /vat-settings` (AC-11), refus `VAT_DEFERRED_ACCOUNT_*` (AC-12), texte de
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (AC-13), `docs/api-external.md` (AC-15), manuel `plan-comptable.tex` (AC-16), mode de
  l'avoir à la date de l'avoir (AC-7) ; Q-1a-1 **tranchée** (C-0-10 : levée de `ConsiderationNotServed` par 87-3a, AC-19, pour la méthode effective seulement),
  Q-1a-3 (code d'une ligne différée non modifiable par le geste « attributs de ligne » : issue à ouvrir au développement) ;
  module pur `kesh_core::accounting::vat_received` pour la **validation** seulement (C-2a-10).
- **D-2 — 87-1b** (lue) : sous-chapitre `sec:recu-tva`, mention sur les pièces, phrase `ecritures-comptables.tex:71-73`,
  texte `received` de `VAT_DOCUMENT_NOT_CODED` gardé et reformulé (87-1b AC-7, alignement sur 86-4a).
- **D-3 — 87-2a, 87-2b** (lues au 2026-12-10) : module pur `kesh_core::accounting::vat_transfert` (calcul du transfert,
  C-2a-10 : distinct de `vat_received`, qui sert la validation), lecteurs `vat_transfert_client.rs` et
  `vat_transfert_fournisseur.rs` ; `restes_de_la_piece_in_tx(PieceRef)` ; accesseur `vat_account_for_transfer(…,
  DesignatedRole)` en verrou partagé (C-2a-11) ; inventaire fermé des sites de règlement et de paiement, annulation avec
  transfert inversé, arrondi au dernier règlement, ventilation par code (`write_off_vat_shares`, 85-5) ; refus
  `409 VAT_DEFERRED_BALANCE_INCONSISTENT` (87-2a) et `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER` (87-2b) ; manuel
  `facturation.tex` (87-2a AC-19) et `factures-fournisseurs-et-paiements.tex` (87-2b AC-16), `rapports-comptables.tex`.
- **D-4 — 87-3a, 87-3b** (lues) : `GET`/`POST /vat-transitions/{year}` (87-3a AC-6, AC-7 ; module
  `vat_mode_transition.rs`, C-3a-6, distinct de `vat_transitions.rs` et de `GET /vat-settings/years/{year}/transitions`,
  laissés à l'epic dédié aux transitions de méthode, hors Epic 87), point d'entrée `transition_de_methode` et raison
  `method_not_served` (C-3a-18), bloc `deferredAccounts` de la concordance d'une période (87-3a AC-13,
  C-3a-9), refus `VAT_TRANSITION_*` (AC-7, AC-11, listés à l'AC-15 de 87-3a), levée de `ConsiderationNotServed`
  pour la méthode effective seulement (AC-19 ; TDFN et taux forfaitaire en reçu toujours refusés), restriction de `TRANSITION_ENTRIES_NOT_PROPOSED` (AC-14) ; manuel `rapports-comptables.tex`, `facturation.tex`,
  `factures-fournisseurs-et-paiements.tex` (87-3a AC-17) ; 87-3b : panneau, bloc de concordance, `sec:recu-transition`, le
  paragraphe « Ce que la concordance ne lit pas » (`rapports-comptables.tex:585` au 2026-12-17) réécrit.
- **D-5 — 87-4** (lue) : `GET /vat-calendar?year=`, constantes nommées (60 jours, 180e et 240e jours, art. 71, 72, 86, 87),
  seuil de libération (Q-0-3), avertissements `VAT_CALENDAR_*`, statut de paiement par `vat_payment` (C-0-12) ; manuel
  `\subsubsection{L'échéancier}` (`sec:echeancier-tva`, après `sec:decompte-tva-payer`, 87-4 AC-19) ; `paiement_tva::paiement_de_la_version`
  (C-4-22) et le réemploi des libellés de statut de paiement de l'Epic 104.
- **D-6 — 87-5a, 87-5b** (lues) : migration `20261219000001_vat_instalments` (P5 à P7, compteurs), routes des acomptes, cible
  `kind: "vat_instalment"`, avertissements `VAT_INSTALMENT*` dont la révocation (Q-0-4), `computedAmountDue`, statut et
  échéance de paiement de l'initiale retenue devenus le reste à payer (`comparaison_de` étendue, C-5a-20, C-5a-21) et champ
  `instalments` du détail d'un décompte ; bras `vat_instalment` de `vatLiabilityPhrases` (87-5b) ; manuel `sec:acomptes-tva` (après `sec:echeancier-tva`, 87-5b
  AC-12), `reconciliation-bancaire.tex` ; une phrase au manuel d'administration (87-5a, sauvegardes et mises à jour).
- **D-7 — Epic 85** (repris dans la branche, `a3e000764` ; fichier `epic-85-documents-codes.md`, fiches `85-*.md`) : noms
  et signatures (AC-12) ; migrations `20261214000001_vat_documents.sql` et `20261217000001_invoice_reverse_charge.sql` ;
  fiches 85-4a, 85-4b, 85-5, 85-7a, 85-7b (texte de `VAT_DOCUMENT_NOT_CODED`) ; **son solde 85-8b (`done`) a relu le
  manuel et `docs/api-external.md`** : trois relectures (85-8b, 104-7, 87-6) touchent les mêmes fichiers ; 87-6, arrivée
  après les deux autres, garde leurs intentions.
- **D-8 — Epic 104** (repris dans la branche, `8fc4dc290` ; fichier `epic-104-comptabiliser-payer.md`, fiches `104-*.md`) :
  proposition `vat_liability`, compte `VatSettlement`, écran du décompte (104-5, `VatFilingPanel`,
  `VatAnnualReconciliation`), `paiement_tva.rs`, `vat-liability-label.ts`, migration `20261215000001_vat_return_payment` ;
  **son solde (104-7, `done`) a relu `rapports-comptables.tex` et `api-external.md`** : 87-6, arrivée après, garde ses
  intentions (`CLAUDE.md` § *Travailler à plusieurs développeurs*), dont `sec:decompte-tva-payer` et les sections de
  paiement de l'API, que 87-5a complète (AC-7, AC-9).
- **D-9 — Epics 83, 84, 86, 88** : formulaire et concordance (83), gel et concordance annuelle (84), TDFN (86 ; la TDFN
  en reçu et l'art. 107 OTVA vont à l'epic dédié aux transitions de méthode, hors Epics 86 et 87),
  gels et convention de prix (88) — aucune attente nouvelle ; les fusions peuvent avoir déplacé des lignes citées.

## Notes de version

*Assemblées par cette story dans le fichier d'epic (AC-11) ; cette section de la fiche ne porte que les entrées corrigées
retenues (aucune à la rédaction).*

## Choix autonomes et questions produit

### Choix

- **C-6-1** — Le plafond de trois est un maximum : sans constat éligible, la story se réduit à la documentation, au
  réalignement et aux notes de version ; elle ne fabrique pas de dette.
- **C-6-2** — Les issues « peu coûteuses » éventuellement transmises (une ou deux P3 ou P4) **comptent dans le plafond de trois**
  (un seul plafond, un seul contrôle), classées avec les mêmes critères.
- **C-6-3** — Une erreur d'écriture de TVA en reçu (transfert, arrondi, annulation) est P1 par nature : elle se traite avant le
  tag, hors plafond, et se nomme à la rétrospective.
- **C-6-4** — Le manuel et `docs/api-external.md` sont relus **contre le code et les catalogues**, pas contre les fiches ; un
  énoncé qu'aucune ligne de code ni aucun test ne soutient est corrigé ou retiré.
- **C-6-5** — Un écart côté Epic 85 ou 104 se trace en issue proposée (on ne touche pas à leurs branches) ; un écart côté
  Epic 87 se corrige dans cet epic.
- **C-6-6** — Aucune clé i18n neuve ni route neuve par cette story, sauf celles qu'une entrée retenue imposerait.
- **C-6-7** (validation P1, type « choix ») — Les changements de contrat de l'epic **qui ne dépendent pas du mode**
  (`computedAmountDue` devenu le reste à payer, et, pour la même version, `paymentDueDate`, `paymentStatus`,
  `interestFrom` jugés sur ce reste tant que le montant n'est pas confirmé, `comparison.computedAmountDue` de la
  proposition et la notice `VAT_AMOUNT_DUE_DIFFERS`, 87-5a ; `VAT_TRANSITION_POSTED_FOR_PIECE` et la fin de
  `TRANSITION_ENTRIES_NOT_PROPOSED` pour un changement de mode, 87-3a) s'écrivent en tête des notes de version, à part de la
  phrase « aucune écriture ne change en convenu », qui ne vaut que pour les écritures.
- **C-6-8** (validation P1, type « choix ») — Les décisions du mainteneur du 2026-12-10 (taux « 8,1 % », conteneur réel de
  chaque écran) s'appliquent à la relecture du manuel de cette story ; la même correction étant due par les soldes 85-8b et
  104-7 sur les mêmes fichiers (tous deux faits), cette relecture garde la correction déjà faite et ne la refait pas.

- **C-6-9** (validation P2, type « choix ») — L'ensemble clos des sites de contrat (AC-9) et l'en-tête des notes de version
  (AC-11) comptent comme changement de contrat les **refus existants qu'un règlement, un paiement ou leur annulation en
  reçu peut désormais rendre** (87-2a, 87-2b) : un geste qui passait en convenu y est refusé en reçu. Ils s'écrivent à
  part des refus neufs.

### Questions produit

- **Q-6-1** — La relecture de `api-external.md` marque-t-elle « depuis la release de l'Epic 87 » ou « depuis la v0.X.0 » ?
  Proposé : **la release de l'Epic 87**, comme pour les Epics 81 et 82 ; remplacé par le numéro à la release (règle « on parle
  d'epics »).
- **Q-6-2** — *(Sans objet depuis le 2026-12-17 : les Epics 85 et 104 sont repris dans la branche, leurs soldes `done` ;
  l'ordre des releases est fixé par la reprise, et les réalignements des AC-12 et AC-13 se font ici, contre leur code.)*
  Question d'origine : si l'Epic 87 sortait avant l'Epic 85 ou 104, qui faisait le réalignement ? Proposé alors : le
  second arrivé.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (`drafted`).
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 8 LOW** ; les quatre MEDIUM viennent de la **fiche d'origine** (première passe, écrite avant les fiches sœurs ;
  aucun recyclage). Code relu au worktree (`c790048a4`, `grep -nF`, lignes citées au rapport de passe). MEDIUM remédiés :
  (1) **AC-9, AC-14** — l'inventaire des sites de contrat n'était pas clos (« plus ceux des fiches ») : refus neufs de 87-2a,
  87-2b, 87-3a et 87-5a, avertissements `VAT_CALENDAR_*` et `VAT_INSTALMENT*`, routes existantes modifiées (concordance,
  détail d'un décompte, annulation d'une facture fournisseur, levée de `ConsiderationNotServed`) ajoutés en ensemble clos ;
  la section « Régler une facture » n'existe pas dans `docs/api-external.md` — remplacée par les titres réels avec leurs
  lignes (`:941`, `:962`, `:1081`, `:1093`, `:1111`, `:1265`, `:1389`, `:2863`) ; table de l'AC-14 remplie depuis 87-3a
  (AC-7, AC-18), 87-4 (C-4-16) et 87-5a (AC-7, AC-8, C-5a-12) ; (2) **AC-11** — l'en-tête des notes disait « rien ne change
  en convenu » alors que `computedAmountDue` change pour toute année annuelle avec acomptes payés (87-5a) et que 87-3a
  ajoute `VAT_TRANSITION_POSTED_FOR_PIECE` et retire un avertissement : en-tête réécrit (C-6-7) ; (3) **D-1, D-3, D-4, AC-12** — réalignement sur les fiches sœurs et le registre : calcul
  du transfert dans `vat_transfert` (C-2a-10, reprise croisée appliquée), fiches 87-2a/87-2b « pas encore écrites » devenues
  lues, bloc `deferredAccounts` (non `deferred`) de la concordance, Q-1a-1 tranchée (C-0-10), accesseur
  `vat_account_for_transfer` à la place de `vat_payable_account_for_write` supprimé par 85-1, renvois « 85-4 » déjà
  réalignés au fichier d'epic (C-0-11) — il ne reste que 87-2a `:8`, `:499` ; (4) **AC-7, AC-13** — décisions du 10.12
  absentes : taux « 8,1 % » (sites `ecritures-comptables.tex:101`, `rapports-comptables.tex:847`) et conteneur réel des
  écrans à la relecture du manuel (C-6-8) ; C-0-12 (un seul calcul `vat_payment`) et C-0-14 (`vatLiabilityTargetLabel` de
  tva4b-6) contrôlés à l'AC-13. LOW remédiés : notes de version sans renvois internes (« porté par 87-1a et 87-2 ») et voix unique du compte différé
  (« juridiction suisse », C-0-3, contre « en CHF ») ; migration de l'Epic 86 nommée (`20261218000001_vat_activities`) ; solde 85-8
  qui relit aussi le manuel et l'API (D-7) ; `scripts/gate-ci.sh` obligatoire à la fin de l'epic (AC-16) ; occurrences hors
  epic de « version ultérieure » listées en une ligne (AC-7) ; `GET /vat-instalments?year=` ; diff des `TODO` filtré par
  commit de l'epic (AC-1 d) ; labels du manuel `sec:echeancier-tva`, `sec:acomptes-tva` (AC-7). Reprises croisées : l'entrée
  qui concerne 87-6 (D-3, `vat_transfert`) est appliquée. Aucun signal de découpage. Statut laissé `drafted` (MEDIUM
  rendus : une passe de plus, autre modèle). Prompt versionné : `87-6-validation-prompt-p1.md`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 5 LOW**. Le MEDIUM vient d'une **remédiation de la P1** (recyclage : l'ensemble « clos » de l'AC-9 et l'en-tête
  des notes de version de l'AC-11 omettaient encore les **refus déjà connus qu'un règlement, un paiement ou leur annulation en
  reçu peut désormais rendre** — `VAT_PERIOD_FILED`, `ACCOUNT_FROZEN`, `VAT_CODE_NOT_REGISTERED`, `VAT_TAX_LINE_NOT_ALLOWED`,
  `CONFIGURATION_REQUIRED`, `DESIGNATED_ACCOUNT_WRONG_TYPE`, le sens neuf de `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` /
  `JURISDICTION_MISMATCH` pour `tax_deferred`, l'audit `invoice.written_off` — que 87-2a et 87-2b, 87-1a écrivent) : AC-9,
  AC-11, C-6-9 ajoutés. Reste de la P1 relu au code (grep -nF, lignes citées au rapport) : routes, rôles, noms de modules,
  lignes du manuel et de `api-external.md`, C-0-12, C-0-14, `vat_transfert`, `deferredAccounts` : justes. LOW remédiés :
  relevé des taux « 8,1 % » complété (`rapports-comptables.tex:535`, `carnet-d-adresses.tex:94` ; le grep fait foi) ;
  formulaire d'année des Paramètres TVA (panneau, 87-1b AC-3 bis) et panneau de transition nommés à la règle d'interface ;
  quatrième grep de contrôle `contre-prestations reçues` et attribution des phrases `:529`, `:561` du manuel (ignorées des trois
  chaînes) ; fin de `VAT_DOCUMENT_NOT_CODED` `received` au contrat ; relevé de `vat_payable_account_for_write` (doc-comments
  compris) à l'AC-12 ; tableau des droits d'`api-external.md` relu contre l'AC-14 ; modification d'écran de 87-1b aux notes de
  version. Reprises croisées : l'entrée 88-4 P1 (`ecritures-comptables.tex:639`, `api-external.md:3087`) appliquée en AC-7
  (réécriture contrôlée) ; celle de `vat_transfert` déjà appliquée. Aucun signal de découpage. Statut laissé `drafted` (un MEDIUM rendu :
  une passe de plus, selon la règle de clôture). Prompt versionné :
  `87-6-validation-prompt-p2.md`.
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 1 LOW**. Les deux MEDIUM viennent de la **remédiation de la P2** (recyclage : la P2 avait déclaré l'ensemble de
  l'AC-9 « clos » et le relevé de `vat_payable_account_for_write` « doc-comments compris », sans les avoir complets) :
  (M1) l'ensemble clos des refus de l'AC-9 omettait `409 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (87-2a S-routes, 87-2b : valeur
  neuve `vat_recoverable` de `details.role`), `INACTIVE_OR_INVALID_ACCOUNTS` (87-2a AC-10, compte différé archivé) et
  `ACCOUNT_ARCHIVED` (87-1a, avoir) — `grep -cF` sur la fiche rendait 0 pour chacun ; (M2) le relevé de l'AC-12 donnait trois
  occurrences de `vat_payable_account_for_write` où `grep -rn` en rend six, dont l'appel de production
  `invoice_settlements_write.rs:784` (chemin de règlement de 87-2a), `:609` et `invoice_write_off.rs:1498`. LOW remédié :
  deux phrases du manuel qui portent « contre-prestations reçues » n'étaient pas attribuées dans l'AC-7
  (`import-bancaire.tex:665`, `ecritures-comptables.tex:71`) ; attribuées. Corrections appliquées dans les seuls AC-7, AC-9 et
  AC-12 ; les autres sites de l'AC-7 (`:529`, `:561`, `:579`, `:556`, `:639`, `:644`, `api-external.md:3087`) et les codes de
  l'AC-9 ont été recontrôlés au code et au manuel (grep -nF, lignes lues) : justes. Reprises croisées : aucune entrée de
  `reprises-croisees.md` ne concerne cette fiche à appliquer en P3 ; la reprise 88-4 P1 reste appliquée. Aucun signal de
  découpage. Statut laissé `drafted` (MEDIUM rendus : une passe de plus, selon la règle de clôture). Prompt versionné :
  `87-6-validation-prompt-p3.md`.
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 3 LOW**. Les deux MEDIUM viennent de la **remédiation de la P3** (recyclage) : (M1) la P3 avait complété l'AC-9 de
  `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `INACTIVE_OR_INVALID_ACCOUNTS` et `ACCOUNT_ARCHIVED` sans propager à l'en-tête des
  notes de version (AC-11), dont la liste ne portait que six refus (`grep -cF` sur la fiche : `SETTLEMENT_COUNTERPARTY` une seule
  occurrence hors Change Log, à l'AC-9) : AC-11 complété ; et `ACCOUNT_ARCHIVED`, refus de l'**avoir** (87-1a, `credit_notes.rs`,
  non d'un règlement), était rangé sous les refus « atteignables par un règlement » : séparé, à la validation ; (M2) l'ensemble
  clos de l'AC-9 omettait `VAT_AMOUNT_DUE_DIFFERS` (notice de tva4b-3 dont 87-5a change la base de comparaison : le reste à payer,
  87-5a l. 346) et les codes de TVA-4b communs à toute cible (`VAT_LIABILITY_NO_LONGER_MATCHES`, `VAT_SETTLEMENT_ACCOUNT_MISSING`,
  `RECONCILIATION_TRANSACTION_NOT_DEBIT`, 87-5b l. 91) désormais rendus pour la cible `vat_instalment` : ajoutés. LOW remédiés :
  AC-12 (phrase du relevé de `vat_payable_account_for_write` dédoublée par la P3 : récrite, six sites) ; AC-9, valeurs de
  `details.role` (le code est en snake_case, `errors.rs:3337` `vat_payable` ; 87-2a écrit `vatPayable` : à reprendre) et
  description des deux cas du refus ; AC-7, occurrences de « contre-prestations reçues » non attribuées (`grep -rnF` : `:555`,
  `:643`, `plan-comptable.tex:72`, `:371`, `:373`, `api-external.md:518`, `:648`, `:1812`, `:1936`, `:2464`, `:3115`). Relu
  juste (grep -nF, lignes lues) : relevé de `vat_payable_account_for_write` (six sites), chaînes et lignes du manuel et de
  `api-external.md`, taux, conteneurs d'écran. Reprises croisées : aucune entrée de `reprises-croisees.md` à appliquer ici qui
  ne le soit déjà. Aucun signal de découpage. Statut laissé `drafted` (MEDIUM rendus : une passe de plus). Prompt versionné :
  `87-6-validation-prompt-p4.md`.
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A). Lentille : la remédiation de la P4 (`ebc2c8042`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**. (M1, recyclage de la P3, ligne retouchée par la P4 sans être
  relevée) l'AC-9 écrivait `409 SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` ; le code rend **400** (`crates/kesh-api/src/errors.rs`,
  `settlement_counterparty_response` : « Réponse **400** », `StatusCode::BAD_REQUEST` ; `docs/api-external.md:984`, `:1001`,
  `:1087` : `400`) : corrigé ; le « 409 » de l'entrée de la P3, plus haut, était faux à sa date et reste tel quel (relevé daté).
  LOW remédiés : (L1) AC-11, parenthèse fermée en trop après `ACCOUNT_ARCHIVED` (ajoutée par la P4), qui sortait la phrase du
  formulaire de la parenthèse du changement de contrat : retirée ; (L2) AC-9, `ACCOUNT_ARCHIVED` rangé « à la validation »
  alors qu'il refuse l'émission de l'avoir (87-1a l. 194) : « à l'émission de l'avoir », le sens nouveau des refus de ligne
  restant « à la validation » ; (L3) AC-7, `docs/api-external.md:3087` attribué à 87-2a et 87-2b par l'insertion de la P3,
  son « (87-1a) » resté orphelin une ligne plus bas : rattaché à 87-1a (AC-15 de 87-1a, texte de
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED`) ; (L4, note de l'orchestrateur) AC-9 et AC-11 : la combinaison neuve `role: vat_payable`,
  `claim: payable` (compte de TVA due d'une acquisition égal au compte créanciers, sans retypage, `GapAccountRole::
  AcquisitionVatPayable`, C-2b-11, 87-2b l. 157-174) et sa clé `error-settlement-vat-payable-account-is-payable` (créée par
  87-2b) ajoutées ; la description du cas fournisseur dit « compte d'impôt préalable » (87-2b l. 194, `vat_recoverable`).
  Relu juste (grep -nF, lignes lues) : `ACCOUNT_ARCHIVED` = `CreditNoteAccountsArchived` (87-1a l. 193-194, `errors.rs`
  `archived_accounts_response`, 400) ; `VAT_AMOUNT_DUE_DIFFERS` (87-5a l. 346, tva4b-3 l. 184 de sa branche) ; codes communs
  de TVA-4b (87-5b l. 91-92 ; `VAT_SETTLEMENT_ACCOUNT_MISSING` tva4b-1 l. 274, `RECONCILIATION_TRANSACTION_NOT_DEBIT`
  existant) ; `details.role` en snake_case (`crates/kesh-db/src/errors.rs:3337`, `vat_recoverable` absent : neuf) ; relevé de
  `vat_payable_account_for_write` (AC-12) ; occurrences de « contre-prestations reçues » de l'AC-7 (grep -rnF, toutes
  attribuées). Valeurs grepées après patch : `409 SETTLEMENT` (seule l'entrée P3 du Change Log), `(87-1a) ; le grep` (0),
  `à la validation, **hors` (0). Reprises croisées concernant 87-6 (D-3 `vat_transfert` ; 88-4 P1 `:639`, `:3087` ; sites
  `:555-556`, `:639`, `:643-644` pris par 87-1b) : toutes appliquées. Aucun signal de découpage. Statut laissé `drafted`
  (un MEDIUM rendu : une passe de plus). Prompt versionné : `87-6-validation-prompt-p5.md`.
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C). Lentille : la remédiation de la P5 (`b5f360187`). Décompte
  avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** ; aucun finding au-dessus de LOW, donc aucun recyclage à
  signaler. (L1) AC-11 : la phrase « le formulaire, le XML et le dépôt servent désormais une année en reçu » suivait
  `ACCOUNT_ARCHIVED ;` dans l'énumération des refus, et se lisait comme un refus de plus : « par ailleurs » ajouté (la
  parenthèse reste équilibrée, 13 ouvertes, 13 fermées). (L2, annotation datée, l'entrée P5 n'est pas réécrite) : son
  « `409 SETTLEMENT` (seule l'entrée P3 du Change Log) » est faux — `grep -nF` en rend trois lignes, celles des entrées P3
  et P5 comprises. Relu juste (`grep -nF`, lignes lues) : statut HTTP des refus de l'AC-9 contre `errors.rs:9427-9456`
  (`Réponse 400`, `StatusCode::BAD_REQUEST`) et `docs/api-external.md:984, 1001, 1087` (`400`), et, pour les codes des
  fiches, contre les tableaux de `docs/api-external.md` et les fiches 87-1a, 87-2a, 87-2b, 87-3a, 87-4, 87-5a, 87-5b (statuts
  concordants : `409 VAT_PERIOD_FILED`, `400 VAT_CODE_NOT_REGISTERED`, `400 VAT_TAX_LINE_NOT_ALLOWED`, `400 CONFIGURATION_REQUIRED`,
  `400 DESIGNATED_ACCOUNT_WRONG_TYPE`, `400 VAT_DEFERRED_ACCOUNT_*`, `409 VAT_DEFERRED_BALANCE_INCONSISTENT`,
  `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`, `400`/`409 VAT_TRANSITION_*`, `404`/`409 VAT_INSTALMENT_*`,
  `400 VAT_RF_REFERENCE_INVALID`) ; combinaison `(VatPayable, Payable)` et clé `error-settlement-vat-payable-account-is-payable`
  (87-2b l. 165 et 366) ; `ACCOUNT_ARCHIVED` de l'avoir (87-1a l. 193-194) ; `details.role` en snake_case
  (`crates/kesh-db/src/errors.rs:3337`, `vat_payable`) ; `api-external.md:3087` rattaché à 87-1a, AC-15 (87-1a l. 279-283) ;
  parenthèses de l'AC-9 (59 ouvertes, 59 fermées). Reprises croisées concernant 87-6 (D-3 `vat_transfert` ; 88-4 P1 `:639`,
  `:3087` ; filet 87-1b) : appliquées, relues. Décisions du 10.12 : « 8,1 % » et conteneurs d'écran sont prescrits à la
  relecture du manuel (AC-7, C-6-8) : le `.tex` n'est pas encore corrigé (`ecritures-comptables.tex:101`,
  `rapports-comptables.tex:535`, `:847`), ce qui est le travail de la story, non un défaut de la fiche. Aucun signal de
  découpage. Statut passé à `ready-for-dev` dans cette entrée (aucun finding au-dessus de LOW). Prompt versionné :
  `87-6-validation-prompt-p6.md`.
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (relecture `etape0-relecture-4-5a-5b-6`,
  points vérifiés au code et aux fichiers de la branche, tête `ca6d3c0db`). Statut laissé `ready-for-dev`. Appliqués :
  **M-1** migration `20261219000001_vat_instalments` (après `20261217000001_invoice_reverse_charge` de l'Epic 85 et
  `20261218000001_vat_activities` de l'Epic 86, désormais antérieure ; `ls crates/kesh-db/migrations` lu) (AC-11, AC-13,
  D-6) ; **M-2** le contrôle « un seul calcul » (AC-13) s'étend aux compositions de `paiement_tva`
  (`comparaison_de`, `echeance_et_statut`, `paiement_de_la_version`, `montant_utilise`) et au `switch` unique de
  `vatLiabilityPhrases` (`reconciliation/vat-liability-label.ts:5-10`), commandes de relevé écrites ; **M-3** relecture de
  `sec:decompte-tva-payer` (`rapports-comptables.tex:761-773`) ajoutée à l'AC-7, des sections de paiement de
  `docs/api-external.md` (« Échéance et statut du paiement », « Référence de paiement et montant », limite de
  « Comptabiliser un décompte » `:3536-3537`) à l'AC-9 ; le changement de `paymentStatus`, `paymentDueDate`,
  `interestFrom` et de la proposition de l'initiale retenue annoncé aux AC-9 et AC-11. LOW : **L-1** lignes du manuel
  recalées (`:495`, `:522`, `:562`, `:687`, `:733`, `:761`) et de l'API (`:3049`, `:3295`, `:3419`, `:3539`), les autres à
  recompter à T4 et T5 (Contexte, AC-9) ; **L-2** solde de l'Epic 85 = 85-8b (`done`), fiches 85-6b, 85-6b1, 85-6b2, 85-8a,
  85-8a1, 85-8a2, 85-8b ajoutées à l'AC-12 (D-7, C-6-8) ; **L-3** `tva4b-7` → `104-7` et autres renvois `tva4b-k`,
  « TVA-4b » → « Epic 104 » hors Change Log ; soldes 104-7 et 85-8b faits : 87-6 arrive après eux et garde leurs
  corrections (taux « 8,1 % » déjà posé dans `rapports-comptables.tex`) (AC-7, D-7, D-8). Reprise croisée du groupe
  87-2b/87-3a/87-3b (`dcbeb069c`) : valeurs `vat_recoverable` et `vat_payable` (recréée, `claim` `receivable` ou `payable`)
  de `details.role` de `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (AC-9, AC-11) ; `transition_art_107` et
  `net_tax_rate_epic_86` ne sont pas cités par la fiche (grep vide). Aucun point écarté. Propagation : `20261216`,
  `85-8`, `tva4b`, `TVA-4b`, `:521`, `:679`, `:2639`, `:2863`, `vat_payable` regrepés sur la fiche (restes légitimes :
  Change Log, mention « ex-TVA-4b ») et sur 87-4, 87-5a, 87-5b.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-6-etape0-ciblee-p1`, 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 8 LOW ; points vérifiés au code et aux fiches, tête `c7572284d`). Statut laissé `ready-for-dev`. Appliqués :
  **M-1** limites des notes de version réécrites (TDFN et taux forfaitaire en reçu refusés, transitions de méthode art. 79,
  81 et 107 OTVA à un epic dédié, intérêt non calculé) ; D-4 et D-9 ne renvoient plus rien à l'Epic 86 ; contrôle ajouté à
  l'AC-12 : reçu servi en méthode effective seulement, `transition_de_methode` et `method_not_served` (87-3a C-3a-18),
  aucun numéro d'epic dans un nom ni une valeur de contrat de l'Epic 87 (grep écrit, occurrences attribuées), aucune
  phrase ne renvoie la TDFN en reçu ou l'art. 107 à l'Epic 86 (AC-11, AC-12, D-4, D-9) ; **M-2** levée de
  `ConsiderationNotServed` et fin de `consideration_not_served` restreintes à la méthode effective (AC-9 ×2, AC-11, D-1,
  D-4), `reason = method_not_served` de `GET /vat-transitions/{year}` nommé à l'AC-9 et à la table RBAC ; symptôme voisin
  traité au même pas : `VAT_DOCUMENT_NOT_CODED` `received` « n'est plus rendu » et « texte retiré » restreints de même —
  la variante reste pour la TDFN et le taux forfaitaire en reçu (87-1b AC-7, alignement sur 86-4a) (AC-9, AC-12, D-2).
  LOW : **L-1** lignes du manuel `:562`, `:585` (AC-7, D-4) et `sec:decompte-tva-payer` `:761-777` (AC-7) ; **L-2**
  valeurs actuelles de `details.role` : `counterparty`, `rounding`, `write_off_nature`, `dunning_fee_income`
  (`kesh-db/src/errors.rs:3543-3551`) ; **L-3** ordre des migrations chronologique (14, 15, 17, 18, 19) ; **L-4** grep de
  l'AC-13 attribué (deux `switch` du module, lecture du bras neutre, `sameVatLiabilityTarget`, attribut
  `data-target-kind`, tests exclus) ; **L-5** C-6-7 complété (`paymentDueDate`, `paymentStatus`, `interestFrom`,
  proposition, notice) ; **L-6** « quatre chaînes » ; **L-7** Q-6-2 déclarée sans objet ; **L-8** trois lignes RBAC (liste,
  proposition, `PUT …/payment`). Propagé depuis 87-5a (même pas) : « tant que le montant n'est pas confirmé » (AC-7, AC-9,
  AC-11, C-6-7) et `vatPaymentOverduePhrase` (87-5b C-5b-13) à l'AC-13. Aucun point écarté. Propagation : `Epic 86`,
  `86-8`, `ConsiderationNotServed`, `consideration_not_served`, `n'est plus rendu`, `:559`, `:579`, `:773`, `trois
  chaînes`, `jugés sur ce reste` regrepés sur la fiche (restes : Change Log, relevés datés du 2026-12-10 de l'AC-7) et
  sur 87-5a, 87-5b (alignés) ; 87-1b `:484` (« Epic 86 (TDFN combinée au reçu) ») relevé, hors groupe, à relire par son
  groupe.
- 2026-12-24 — Découpée en 87-6a (code et tests) et 87-6b (textes) par le coordinateur ; statut `split`. Historique ci-dessus inchangé.
