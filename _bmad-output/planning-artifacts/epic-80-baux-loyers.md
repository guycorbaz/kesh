# Epic 80 — Baux et loyers

*Recadré le 2026-12-05 sur les baux et les loyers, d'après les décisions de Guy du même jour
(`gestion/decisions.md`, « 2026-12-05 après-midi, Epic 80 »). Il remplace l'Epic 80 « Factures récurrentes :
loyers, abonnements, cotisations », né le 2026-12-03 du découpage de l'Epic 70, qui n'avait jamais commencé.
Branche `epic/80-baux-loyers`, partie de `origin/main` à `3c4742202` (après la v0.24.1). Issue principale : **#223**
(P2), pour son versant « loyers » ; abonnements et cotisations restent à #223 pour un epic ultérieur.*

**Échéance.** Guy facture ses loyers dans Kesh dès **janvier 2027**. **Repli** : si l'epic n'est pas dans `main` vers
le **30 décembre 2026**, Guy fait ses factures de janvier à la main ; il est présent pendant les fêtes pour mettre le
NAS à jour.

## Objet

Tenir dans Kesh la **fiche de bail** — le contrat d'un loyer — et produire chaque mois, d'un geste, les **brouillons
des factures de loyer** de tous les baux, une par bail, à relire puis à valider en lot. Le loyer n'est pas un
article : il vit dans la fiche de bail, avec son historique. Les acomptes de charges restent hors de la fiche : ils se
facturent à part, par des factures séparées (B3).

## Décisions de Guy (2026-12-05)

- **B1 — La fiche de bail** est le contrat récurrent d'un loyer. Elle porte : les parties et l'objet (locataire,
  objet loué, adresse) ; les dates (entrée, durée fixe ou indéterminée, fin éventuelle) ; le **loyer mensuel et son
  historique** (montant, valable dès telle date) ; l'échéance, **notée à titre d'information** (texte libre, elle ne
  pilote pas la facturation ; « la fiche a tous les éléments du bail ») ;
  le préavis et les termes de résiliation ; le taux de référence et l'IPC à la signature, la date de la dernière
  adaptation (information seulement) ; la **garantie** (case à cocher, montant, banque, date — information seulement,
  aucune écriture) ; une remarque ; le **compte de produit** et le **traitement TVA**, portés par la fiche avec des
  valeurs proposées (« Produits des loyers », « exclue, art. 21 LTVA »).
- **B2 — Le loyer n'est plus un article.** L'epic ne passe pas par les prix datés de l'Epic 70 et n'en dépend plus.
- **B3 — Une seule facture par bail et par mois, celle du loyer**, sur le compte du loyer de la fiche. **Les
  acomptes de charges ne figurent pas sur la fiche de bail** : ils se facturent à part, par des factures séparées,
  pour le moment ; le module des charges (décompte) viendra plus tard (#877). *(Réécrite le 2026-12-05 au soir par
  Guy, réponse aux questions Q2 et Q4 de la 80-1a ; elle disait d'abord « deux factures, deux comptes ».)*
- **B4 — Factures datées du 1er du mois**, jour calendaire ; échéance le 1er. L'échéance notée sur la fiche (B1) ne
  change pas cette règle.
- **B5 — Un paiement reçu d'avance** passe par un compte « loyers reçus d'avance » (option A de l'analyse) : une
  phrase au manuel, sans code.
- **B6 — Une période annulée par un avoir reste « facturée »** ; on la refait à la main.
- **B7 — La facture mentionne la période concernée** (« Loyer du 01.01.2027 au 31.01.2027 ») et, si possible, aussi
  le message de la QR-facture.
- **B8 — Hors de l'epic** : abonnements et cotisations, contact « membre », création en série ; ils réutiliseront
  plus tard le moteur, avec des articles. Le **rapprochement par IBAN** (ancienne 80-3) sort aussi.

Les décisions D1 à D11 de l'ancien Epic 80 (reprises de l'Epic 70) ne valent plus que là où elles ne contredisent pas
B1 à B8 : D1 (clients seulement), D3 (une facture est toujours produite), D4 (rien n'entre dans les livres sans geste
de l'utilisateur : brouillons, puis validation en lot ; pas de tâche planifiée). **Ne valent plus** : D2 (révisée par
B3), D5, D7 et D8 (prix datés et prorata par l'article, remplacés par B1 et B2), D9 (envoi par e-mail du lot : hors
de la première version, voir Q-E3), D10 (contrat générique : B8), D11 (sans objet).

## Stories

| Story | Objet | Modules (≤ 5) | Migration |
|---|---|---|---|
| **80-1a-fiche-de-bail** | la fiche de bail, **serveur** : table, historique daté du loyer, échéance notée, règles et refus, protection du compte du loyer (F18), routes, audit, sauvegarde, import, export, guide de l'API, manuel d'administration, F18 aux chapitres existants du manuel de l'utilisateur, corrections voisines | **4** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `<horodatage>_leases.sql` |
| **80-1b-fiche-de-bail-ecran** | la fiche de bail, **écran et chapitre** : liste, fiche, entrée de menu « Factures récurrentes », i18n de l'écran, chapitre « Factures récurrentes » (six sous-sections sur les baux) du manuel de l'utilisateur, recette visuelle, E2E `leases.spec.ts` ; emploie le socle de l'Epic 98 (`PageHeader`, `ui/table`, `StatusBadge`, `Amount`) ; **dépend de la 80-1a (close)** ; fiche réalignée le 2026-12-10 | **2** : `frontend/…/leases`, `kesh-i18n` | non |
| **80-1c-code-tva-du-bail** | le **code TVA** du bail (décisions de Guy du 2026-12-24, qui remplacent Q-E4) : dans la migration non publiée `20261224000002_leases.sql`, `vat_rate` remplacé par `vat_code_id` facultatif (clé vers `vat_codes`, le bail devient un emploi du code) ; contrôle du code à la saisie (pas de l'inscription) ; champ calculé `vatCodeIssue` (code désactivé, société non inscrite, année non réglée, méthode incompatible) ; `VatCodeSelect` dans `LeaseForm`, marque « Code TVA à revoir » dans la liste ; textes, guide de l'API, manuel ; **avant la 80-2a** (Q6) | **5** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | la migration `leases`, **modifiée avant publication** |
| **80-1d-baux-a-la-charte** | mise à la charte du **formulaire et de la page des baux** (issue **#2219**, P3, milestone v0.30.0) : champs de date et liste hors des composants de la charte, 20 lignes par page ; **après la 80-1c, jamais en parallèle** (elle réécrit le même `LeaseForm.svelte`) ; fiche `80-1d-baux-a-la-charte.md`, sur sa propre branche | **≤ 2** : `frontend/…/leases`, `kesh-i18n` si un texte change | non |
| **80-2a-lot-du-mois-serveur** | « Préparer les factures du mois » : pour chaque bail actif, **un seul** brouillon, celui de la facture de loyer, daté du 1er, échéance le 1er ; **garde d'unicité (bail, période) en base** ; période sur la ligne de facture et dans le message de la QR-facture ; compte rendu bail par bail, **dont le bail dont le locataire n'a pas d'adresse complète** (le PDF de sa facture exige un NPA et une localité, F17 de la 80-1a) ; validation en lot selon le **pattern batch** (`FailedProposal`) ; **le lot juge le code TVA du bail (80-1c) à la date du loyer**, par la pré-passe existante (`vat_lines::pre_passe_par_positions`) **et par `premier_refus_de_fond`, le « 3 bis » compris** — sans quoi l'option en dette fiscale nette ou au forfait passerait, et l'avis « Kesh ne préparera pas la facture » de la fiche du bail serait faux *(revue de code de la 80-1c, passe 3, L4)* : code refusé à cette date (désactivé, imposé sans inscription, non valide pour la méthode) → **aucun brouillon**, le compte rendu dit pourquoi (décision de Guy du 2026-12-24, Q3) ; une **catégorie sans taux** à la date n'est pas refusée par la pré-passe, qui en jette l'avertissement : **la 80-2a juge ce cas elle-même** *(corrigé le 2026-12-24 au soir, relecture du contributeur)* ; **année TVA non réglée** à une date **couverte par une inscription** (motif `AnneeNonReglee`) → aucun brouillon, quel que soit le code, le compte rendu dit « réglez l'année TVA AAAA dans *Paramètres TVA*, puis relancez le lot » (décision de Guy du 2026-12-24, Q-N6, précisée le soir) ; ligne du loyer au type de prix `net`, le loyer de la fiche s'entendant hors taxe (Q-N7) ; code admis → ligne codée, taux du code à la date ; bail sans code → ligne à 0 % sans code saisi, la proposition ordinaire joue, le taux passe `ensure_rates_valid` ; `VAT_CODE_REQUIRED` et `VAT_DOCUMENT_NOT_CODED` de la validation vont dans `failed[]` et la réponse du lot *(réécrit le 2026-12-24 : la vérification du taux par `verify_vat_rates_against_db` ne vaut plus, la fiche ne portant plus de taux)* | **4** : `kesh-core` (période, libellés), `kesh-db` (**migration** : colonnes du lien bail–facture et contrainte unique), `kesh-api`, `kesh-i18n` | **oui** : `<horodatage>_invoice_lease_period.sql` |
| **80-2b-lot-du-mois-ecran** | l'écran du lot : choix du mois, aperçu, compte rendu, validation en lot, **PDF du lot** (un seul fichier à imprimer ; **il ne se produit pas pour un bail dont le locataire n'a pas d'adresse complète**, F17 de la 80-1a, et le compte rendu le dit) ; manuel, recette visuelle, E2E | **≤ 4** : `frontend/…/leases`, `kesh-api` (route du PDF du lot), `kesh-qrbill` si l'assemblage du PDF s'y fait, `kesh-i18n` | non |
| **80-2c-prorata-entree-sortie** | prorata du loyer du mois d'entrée et du mois de sortie dans le lot (décision de Guy du 2026-12-05, Q-E2 : « à ajouter rapidement ») ; méthode de calcul (jours réels du mois ou mois de 30 jours) et arrondi à fixer par la fiche, question au Project Lead ; manuel | **≤ 4** : `kesh-core` (calcul), `kesh-api`, `kesh-i18n`, `frontend/…/leases` si l'aperçu l'affiche | non prévue |
| **80-3-solde** | dette des stories de l'epic, plafonnée à **6 issues** | selon la dette | non |

*Hors de l'epic, même release* : la story de l'issue **#2218** (P2, milestone v0.30.0) — aucune mention de TVA au PDF ni à
l'écran d'une facture d'une société hors inscription. Elle touche toute facture, non les seuls loyers (décision de Guy du
2026-12-24) ; la 80-1c n'en promet rien et son manuel y renvoie. Elle ne dépend d'aucune story de l'epic et n'en bloque
aucune.

L'ancienne 80-2 (« préparation du lot du mois ») touchait six modules (`kesh-core`, `kesh-db`, `kesh-api`,
`kesh-i18n`, le frontend, `kesh-qrbill` pour le PDF du lot) : **découpée au kickoff** en 80-2a (serveur) et 80-2b
(écran et PDF), règle de splitting préventif. Signal déclaré au Project Lead avec ce kickoff. La 80-1a touchait
**cinq** modules ; sa validation a recyclé deux fois (P3, P4, défauts nés de F18). **Coupe accordée par Guy le
2026-12-05** : la 80-1a garde le serveur (T1 à T5 de sa fiche), la **80-1b** prend l'écran, le chapitre « Factures
récurrentes », la recette visuelle et l'E2E de l'écran.

**Ordre** : 80-1a, puis 80-1b, puis **80-1c** (avant la 80-2a, décision de Guy du 2026-12-24, Q6), puis 80-2a, puis
80-2b, puis 80-2c, puis 80-3. La **80-1d** part de la 80-1c close (même `LeaseForm.svelte`), jamais en parallèle ; elle
peut avancer pendant la 80-2a, qui ne touche pas l'écran. La story de #2218 est indépendante. La 80-2a dépend de la table des baux (80-1a), non de l'écran ; la 80-2b de la route du lot
(80-2a) ; la 80-2c du lot (80-2a, et 80-2b si l'aperçu affiche le prorata).

**Taille** : huit stories (80-1c et 80-1d ajoutées le 2026-12-24), dans la borne de l'epic (huit à dix, une semaine). Les P3 et P4 peu coûteuses des modules
touchés (§ Issues) s'y ajoutent sans dépasser cette borne.

### Ce que chaque story porte au manuel (rappel, détail dans les fiches)

- **80-1a** : protection du compte du loyer (F18) dans les chapitres existants (`plan-comptable.tex`,
  `comptabilite-multi-devises.tex`) ; correction de la phrase « le niveau 3 … est la mise en demeure » du chapitre de
  la facturation et des entrées « Mise en demeure » et « Rappel » du glossaire ; export de souveraineté ; manuel
  d'administration : sauvegarde d'avant la mise à jour (migration), paragraphe « Compatibilité » des sauvegardes (les
  deux directions), règle « mêmes tables », compte du registre d'audit. Le **texte du modèle d'e-mail** du niveau 3
  n'est pas dans l'epic : issue à ouvrir par l'orchestrateur, décision de Guy.
- **80-1b** : chapitre neuf « Factures récurrentes » du manuel de l'utilisateur (FR) : chaque règle et chaque refus de la
  fiche de bail, les droits ; les phrases « hors sujet » de l'analyse des loyers (garantie hors des livres,
  adaptation du loyer non calculée, rappel de niveau 3 qui n'est pas la mise en demeure de l'art. 257d CO, colocation,
  résiliation dans Kesh qui ne vaut pas résiliation du bail, modèle d'e-mail du niveau 3 qui emploie le mot « mise en
  demeure » sans en avoir l'effet, acomptes de charges facturés hors de la fiche) ; renvoi de `facturation.tex` vers
  ce chapitre.
- **80-2a / 80-2b** : le lot (préparer, relancer, période déjà facturée, période annulée par un avoir qui reste
  facturée — B6 —, exercice 2027 à créer avant le lot de janvier, brouillons qui ne suivent pas les changements de la
  fiche, mois d'entrée et de sortie à corriger à la main tant que la 80-2c n'est pas livrée), le **paiement reçu
  d'avance** par le compte « loyers reçus d'avance » (B5), la période dans la QR-facture.
- **80-2c** : le prorata du mois d'entrée et du mois de sortie, sa méthode et son arrondi ; la phrase « corriger à la
  main » de la 80-2a se retire.

## La période dans la QR-facture (proposition pour la 80-2a)

**Aujourd'hui** (`crates/kesh-api/src/routes/invoice_pdf_service.rs`, `qr_unstructured_message`, l. 385, et
`build_qrbill_inputs`, l. 503-516) : le champ « message non structuré » (`Ustrd`, 140 caractères au plus,
`kesh_qrbill::validation::USTRD_MAX`) porte « `<préfixe> <numéro>` », soit « Facture F-2027-0001 » (clé
`invoice-qr-message-prefix`, dans la langue du document) ; un rappel porte « Rappel N de la facture X »
(`reminder-qr-message-prefix`). Le rapprochement lit la **présence du numéro** dans ce message, non le préfixe.

**Proposé** : la facture issue d'un bail ajoute la période après le numéro, séparée par une virgule, en caractères
ASCII seulement (le jeu de caractères de la QR-facture refuse le tiret demi-cadratin et le point médian) :

| Facture | Message (FR) | Longueur |
|---|---|---|
| loyer | `Facture F-2027-0001, loyer du 01.01.2027 au 31.01.2027` | 54 |
| loyer (DE) | `Rechnung F-2027-0001, Mietzins vom 01.01.2027 bis 31.01.2027` | 60 |

- La formule vit dans les quatre catalogues (clé `lease-qr-period-rent`, avec `$from` et `$to` au format
  `JJ.MM.AAAA`). Il n'y a pas de facture d'acompte de charges issue d'un bail (B3).
- **Le numéro ne se coupe jamais** : si le message dépasse 140 caractères (un préfixe très long), c'est la période
  qui tombe, puis le préfixe, comme aujourd'hui. Un test borne la plus longue des quatre langues avec un numéro de
  la longueur maximale.
- Le **rappel** d'une telle facture garde son message actuel (« Rappel N de la facture X ») : la période est déjà sur
  la facture rappelée.
- La période figure aussi dans la **désignation de la ligne** : « Loyer du 01.01.2027 au 31.01.2027 — <objet loué> ».

## Section de lancement

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, sous l'objet « [Kesh synchro] Epic 80 : début ».*

### Périmètre

Fiche de bail, préparation du lot mensuel des factures de loyer, validation en lot, PDF du lot, prorata d'entrée et
de sortie (80-2c). Hors périmètre (B8) : abonnements, cotisations, création en série, envoi du lot par e-mail (Q-E3),
rapprochement par IBAN, acomptes de charges (hors de la fiche, factures séparées, B3) et décompte des charges (#877),
calcul des adaptations de loyer.

### Modules et fichiers touchés, par story

| Story | Modules | Fichiers principaux |
|---|---|---|
| 80-1a | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | `kesh-core/src/leases/` (neuf) ; `kesh-db/migrations/<horodatage>_leases.sql`, `entities/lease.rs`, `repositories/leases.rs` (neufs), `backup.rs`, `errors.rs` et `repositories/invoices.rs` (fonction pure partagée `revenue_account_rejection`), `repositories/accounts.rs` (désignation d'un compte par un bail, F18 ; garde de l'article réutilisée telle quelle, `designation_refusal_in_tx`), `test-schema/` (régénéré), `tests/migrations_upgrade_path.rs` ; `kesh-api/src/routes/leases.rs` (neuf), `lib.rs`, `errors.rs`, `audit_labels.rs`, `exports/global.rs`, `exports/csv_tables.rs`, `routes/invoices.rs` (extraction de la garde du contact, en enveloppe), tests `onboarding_audit_e2e.rs`, `admin_full_export_e2e.rs`, `audit_route_registry.rs` ; `kesh-i18n/locales/*/messages.ftl` (codes d'erreur, audit, texte de l'export « 33 tables ») ; `frontend/src/routes/(app)/export/+page.svelte` (repli « 33 tables », une page de `routes/`, non un domaine) ; `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`, `comptabilite-multi-devises.tex` (F18), `facturation.tex`, `annexes.tex`, `exports-de-souverainete.tex`, `administration/sauvegarde-et-restauration.tex`, `administration/mise-a-jour-de-kesh.tex`, `administration/le-serveur-mcp.tex` (règle « mêmes tables »), `administration/securite.tex` (compte du registre d'audit), `utilisateur/premier-demarrage.tex` (tableau des rôles, « baux ») ; `frontend/src/lib/features/accounts/fx-accounts.ts` et `account-options.ts` (doc-comments seuls, aucun changement de comportement : le module `features/accounts` n'est pas compté) ; tests `pre_upgrade_backup/tests.rs`, `sauvegarde_avant_migration.rs`, `admin_full_import_e2e.rs`, `exports_global_e2e.rs` ; `docs/api-external.md`, `docs/migrations-idempotence-audit.md` |
| 80-1b | `frontend/…/leases`, `kesh-i18n` | `frontend/src/lib/features/leases/` et `frontend/src/routes/(app)/leases/` (neufs), `routes/(app)/+layout.svelte` (menu), `i18n-keys.test.ts`, `features/accounts/account-autocomplete-retry-inventory.test.ts` (sonde positive 10 à 11 balises : un test, non un module), `frontend/tests/e2e/leases.spec.ts` (neuf) ; `kesh-i18n/locales/*/messages.ftl` (clés `leases-…` de l'écran) ; `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` (neuf), `user-manual.tex`, `docs/manual/chapitres.txt`, `facturation.tex` (renvoi vers le chapitre) |
| 80-1c | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | `kesh-core/src/leases/` (avertissement du code) ; `kesh-db/migrations/20261224000002_leases.sql` (modifiée avant publication), `migrations.sha384`, `test-schema/`, `entities/lease.rs`, `repositories/leases.rs`, `repositories/vat_codes.rs` (`EMPLOIS`), `backup.rs` (commentaires) ; `kesh-api/src/routes/leases.rs`, `errors.rs`, `exports/csv_tables.rs` ; catalogues ; `features/leases/`, `routes/(app)/leases/+page.svelte`, `components/ui/formulaires-inventory.test.ts` (ligne `LeaseForm.svelte` retirée de `SELECTS_BRUTS`, total 47 : un test, non un module) ; `docs/api-external.md`, `docs/migrations-idempotence-audit.md`, `factures-recurrentes.tex`, `rapports-comptables.tex` (codes employés) |
| 80-1d | `frontend/…/leases`, peut-être `kesh-i18n` | `features/leases/LeaseForm.svelte`, `routes/(app)/leases/` (après la 80-1c) |
| 80-2a | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | `kesh-db/migrations/<horodatage>_invoice_lease_period.sql`, `repositories/invoices.rs`, `repositories/leases.rs`, `backup.rs` ; `kesh-api/src/routes/leases.rs` (lot), `routes/invoice_pdf_service.rs` (message de la QR) ; catalogues |
| 80-2b | `frontend/…/leases`, `kesh-api`, `kesh-i18n`, peut-être `kesh-qrbill` | écran du lot, route du PDF du lot ; manuel |
| 80-2c | `kesh-core`, `kesh-api`, `kesh-i18n`, peut-être `frontend/…/leases` | calcul du prorata (`kesh-core/src/leases/`), lot de la 80-2a ; manuel (chapitre « Factures récurrentes », sous-section *Ce que la fiche ne fait pas*) |

**Recoupements à surveiller** : `frontend/src/routes/(app)/+layout.svelte` (menu : l'Epic 91, qui vient après la TVA et n'est pas dans `main` au 2026-12-10, réécrit le menu ; la 80-1b place l'entrée « Factures récurrentes » dans le menu à trois groupes en place, groupe *Quotidien*, et l'Epic 91 la déplace dans « Ventes ») ; **Epic 100** (98-4 tableau, 98-5 formulaires, 98-6 dates, 98-7 erreurs, v0.27.0) : la 80-1b emploie ce qui est dans la branche à son T0 et déclare le manque, sans modifier `components/ui` (fiche 80-1b § *Recoupements*) ; `crates/kesh-db/src/backup.rs` et `crates/kesh-db/tests/migrations_upgrade_path.rs`
(toute branche qui ajoute une migration : l'Epic 70 sur `epic/70-factures-recurrentes`, les epics de la TVA du
contributeur) — les compteurs se recomptent après la fusion ; `docs/manual/fr/chapitres/utilisateur/facturation.tex`
et `annexes.tex` (Epic 77, réécriture des manuels : la 80-1a n'y change qu'une phrase et une définition) ;
`crates/kesh-api/src/routes/invoice_pdf_service.rs` (80-2a, et la story de #2218, hors de l'epic) ; les epics 81 à 88
(TVA, réservés au contributeur), pour le code TVA du bail (80-1c : codes `EXCLU` et `OPTION`, avertissements, questions
C1 à C4, C8, Q-N6 et Q-N7 soumises à l'agent du contributeur).

### Migrations

- **80-1a** : `<horodatage>_leases.sql` — tables `leases` et `lease_rents`, ajouts seuls, aucune donnée écrite. Redatée
  `20261224000002_leases.sql` le 2026-12-24, puis **modifiée en place par la 80-1c** (décision du Project Lead du
  2026-12-24 : `vat_rate` devient `vat_code_id`, clé vers `vat_codes`) : permis parce qu'elle n'est pas publiée
  (P8) ; empreinte de `migrations.sha384` recalculée, squash régénéré, toute base persistante qui l'a vue se recrée.
- **80-2a** : `<horodatage>_invoice_lease_period.sql` — colonnes du lien entre une facture et son bail (bail, début
  et fin de période), contrainte unique (bail, début de période), ajouts seuls. Pas de colonne de type : une seule
  facture par bail et par mois (B3).
- Les deux sont **non breaking** (pas de bump de `kesh_version_min_required`, qui reste 0.17.6). La release fait monter
  **`b`** ; la sauvegarde complète d'avant la mise à jour (base, `.keshbackup`, dossier des documents) est
  obligatoire, écrite en tête des notes de version et au manuel d'administration. Horodatages fixés au T0 de chaque
  story, strictement postérieurs à toute migration de `main` et des branches d'epic ouvertes.

### Release visée

**v0.30.0** (numéro provisoire jusqu'au tag ; la v0.29.0 est publiée depuis le 2026-12-24), au plus tard le **30 décembre 2026** dans `main`.

*2026-12-24* : release visée portée de v0.27.0 à v0.30.0 (décision de Guy du 2026-12-22 : 0.30.0 pour les loyers, Epics 70 et 80) ; à la reprise de `main` v0.29.0, la migration de la fiche de bail est redatée `20261224000002_leases.sql` (ex-`20261207000001`, décision du Project Lead du 2026-12-24), non publiée.

### Dépendances

- **dépend de** : rien (l'Epic 70 n'est plus une dépendance, B2).
- **bloque** : rien.
- **voisin de** : #877 (décompte des charges), Epic 70 (prix datés, pour les abonnements futurs), Epics 81 à 88
  (TVA), Epic 77 (manuels).

### Issues

- **#223** (P2) : versant loyers. Elle **reste ouverte** après l'epic (abonnements et cotisations, B8) ; ses commits
  la citent en `refs #223`.
- Issues P3 et P4 peu coûteuses des modules touchés : à relever au kickoff par le Project Lead (aucune commande `gh`
  n'a été lancée pour ce fichier) et à déclarer ici avant la première fiche de développement.

## Questions au Project Lead — tranchées par Guy le 2026-12-05

- **Q-E1 — Le compte de l'acompte de charges.** **Sans objet** (tranchée par Guy le 2026-12-05) : les acomptes de
  charges ne figurent pas sur la fiche de bail et se facturent à part (B3) ; la fiche n'a qu'un compte, celui du
  loyer. *(La question portait sur le type du compte d'acompte : Kesh n'accepte sur une ligne de facture qu'un compte
  de produit, alors qu'un acompte se tient d'ordinaire au passif, #877.)*
- **Q-E2 — Prorata d'entrée et de sortie.** **Tranchée par Guy le 2026-12-05** : aucun prorata dans la première
  version du lot (80-2a) ; le brouillon du premier ou du dernier mois se corrige à la main avant validation, et le
  manuel le dit. **Mais à ajouter rapidement** : story **80-2c « prorata d'entrée et de sortie »**, juste après la
  80-2b. La phrase du manuel s'écrit au chapitre des baux (80-1b) et se retire avec la 80-2c.
- **Q-E3 — Envoi du lot par e-mail.** **Tranchée par Guy le 2026-12-05, recommandation confirmée** : hors de cette
  version (papier et PDF du lot seulement) ; chaque facture validée s'envoie déjà une à une depuis sa fiche.
- **Q-E4 — TVA « exclue » à 0 %.** **Remplacée le 2026-12-24 par la décision de Guy** : la fiche de bail porte un
  **code TVA** (facultatif), trois cas dès la v0.30.0 (loyer exclu, loyer imposé par option si le bailleur est inscrit,
  bailleur non inscrit) ; story 80-1c. Texte d'origine, pour l'histoire : **Tranchée par Guy le 2026-12-05, recommandation confirmée** : la fiche porte un
  **taux** (comme un article), proposé à 0 % ; le taux garde son libellé « 0,00 % — Exonéré », et l'écran porte à
  côté l'aide « exclue, art. 21 LTVA ». Kesh ne distingue pas « exclue » d'« exonérée » au décompte de TVA ; pour un
  bailleur non assujetti, sans effet. La distinction relève des epics de la TVA.

## À l'intégration (relevé du 2026-12-10)

- **Nombre de tables de l'export** : la 80-1a écrit « 33 tables » (31 de main + `leases` + `lease_rents`) dans `frontend/src/routes/(app)/export/+page.svelte` ; la 70-1b-1 (Epic 70) écrit « 32 tables » (31 + `product_prices`) et ajoute la garde G32 (`crates/kesh-api/tests/textes_coherents.rs`), qui compte depuis `TABLES_EXPORTEES` : fusionnés, les deux epics donnent **34**, G32 rougira sur le texte, qui se corrige à 34 sur la branche de release.
