# Epic 96 — Corrections P2 : règlement d'un lot, versement de prestataire, facture modifiée, comptes bancaires

*Créé le 2026-12-05 par la réduction de l'Epic 89 ; kickoff ouvert le 2026-12-07 (rédigé par l'orchestrateur, Opus 5.5).* Branche `epic/96-corrections-p2`, partie de `origin/main` à la v0.25.0 (`23537470a`) ; `main` porte depuis la refonte du site (`19a1a43ed`). Release visée : **v0.26.0** (milestone 15, échéance 2026-12-18), numéro **provisoire** jusqu'au tag. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Orientation de Guy du 2026-12-07** : « j'aimerais vraiment dépiler les bugs » ; la release n'a pas à être courte. L'epic reste pourtant sous la borne de durée de CLAUDE.md (§ *Numérotation des versions* : huit à dix stories au plus, une semaine environ) : il compte quatre corrections et la solde.

## Stories

Règle « une issue de comportement par story » (§ *Cadence*). Les quatre P2 viennent de l'Epic 89 (elles y portaient les numéros 89-2 à 89-5), sorties à la réduction du 2026-12-05. Les modules sont ceux du kickoff de l'Epic 89, **relevés à nouveau au code de `main` pour la 96-1** ; les trois autres lignes sont à confirmer à chaque fiche.

| Story | Ex- | Issue | Priorité | Modules (production) | Migration |
|---|---|---|---|---|---|
| 96-1-lot-reglement-arrondi | 89-2 | #1844 | P2 | `kesh-db` (`payment_batches.rs` : `validate_invoice_for_batch`), `kesh-i18n`, frontend `payment-batches`, manuel | non |
| 96-2-versement-prestataire-ecrit-deux-fois | 89-3 | #1850 | P2 | `kesh-db` (une lecture par page), `kesh-api` (`provider_accept.rs` : chargement de la revue), `kesh-i18n`, frontend `provider` (ligne et pastille bleues), manuel ; `kesh-reconciliation` seulement si inévitable ; ni `errors.rs` ni `write_provider_entry` ; **drafted**, réécrite le 2026-12-08 (signal bleu, décision de Guy) | aucune attendue (EXPLAIN à confirmer) |
| 96-3-facture-modification-reponse-perdue | 89-4 | #1828 | P2 | `frontend/src/lib/components/invoices` (`InvoiceForm`), `kesh-i18n` | non |
| 96-4-comptes-bancaires-relecture-perimee | 89-5 | #1856 | P2 | `frontend/src/lib/features/bank-accounts` (page `bank-accounts`) | non |
| 96-6-ide-de-la-societe | — | #1959 | P2 | `kesh-api` (`routes/companies.rs` : route `PUT /companies/current/ide`, `lib.rs`, `onboarding.rs` : contrôle partagé), `kesh-i18n`, frontend *Paramètres* (`settings/+page.svelte` : cinquième bloc d'édition, comme les quatre voisins ; `features/settings`), manuel (`facturation.tex`, `onboarding.tex`, `premier-demarrage.tex`, `securite.tex`) ; **fichier commun avec l'Epic 91 (91-1a1) et avec les Epics 81 à 83 (page Paramètres)** ; **ready-for-dev** le 2026-12-08, validations P1, P2 et P3 (0/0/0/5) remédiées le même jour (décision de Guy : l'IDE est facultatif, l'effacement est permis), retenue par Guy pour la v0.26.0 | non |
| 96-8-cout-investi | — | #1981 | P2 | `kesh-report` (`project_report.rs` : `generate_project_return`), manuel (chapitre *Comptabilité analytique*, règle R045) ; **review**, 2026-12-08 ; décision de Guy du 2026-12-08 (le coût investi ne compte que les charges et les immobilisations) ; voie : comptes d'actif numérotés de 14 à 18 ; Q1 à Guy | non |
| 96-11-avoir-facture-reglee | — | #1878 | P3 | frontend `routes/(app)/invoices/[id]` (dialogue « Créer un avoir »), `kesh-i18n` (une clé, quatre locales), manuel (`facturation.tex`) ; ajoutée le 2026-12-08, **drafted** ; recoupe l'Epic 95 sur la même page (une ligne, sans chevauchement) | non |
| 96-9-lot-factures-deja-en-lot | — | #1879 | P3 | `kesh-db` (`supplier_invoices.rs` : liste), `kesh-api` (`routes/supplier_invoices.rs`), frontend `payment-batches` et types `supplier-invoices`, `kesh-i18n`, manuel, `docs/api-external.md` ; **drafted** le 2026-12-08 (champ additif `openPaymentBatchId`, case grisée ; sœur : 96-10) | non |
| 96-7-export-droits | — | #1982 | **P1** | `kesh-api` (`lib.rs` : route déplacée dans `comptable_routes`, `routes/exports.rs` : garde anti-clé selon Q1), `kesh-i18n` (deux messages de l'écran), frontend (`routes/(app)/+layout.svelte`, `routes/(app)/export/`), manuel (`exports-de-souverainete`, `tracabilite-journal-d-audit`, `securite`, **conflit avec la 77-13**), `docs/api-external.md` ; **fichiers communs avec les Epics 80 (80-1a : `export/+page.svelte`, catalogues) et 91 (menu)** ; **drafted** le 2026-12-08 (décision de Guy du 2026-12-08 : réservé Comptable et Administrateur ; **Q1 ouverte** : sort des clés d'API, recommandation A ; validation P1 0/0/1/8 remédiée le 2026-12-08, P2 ciblée à lancer ; la variante B demande un complément de fiche et une nouvelle passe) ; ⚠️ retrait d'un accès aux notes de version | non |
| 96-5-solde-dette-epic | — | — | — | dette des stories de l'epic ; plafond d'issues **à fixer par le Project Lead** (question Q1) | non |
| 96-10-payer-facture-en-lot | — | #1880 | P3 | `kesh-db` (`payment_batches.rs`, `supplier_invoices.rs` : une lecture dans la vue), `kesh-api` (`supplier_invoices.rs` : champ additif `openPaymentBatch`), `kesh-i18n`, frontend `supplier-invoices` (fiche), manuel, `docs/api-external.md` ; **review** le 2026-12-09 (revue P1 : 6 LOW corrigés ; `payment-batches.spec.ts`, `supplier-open-batch-page.test.ts`) ; recoupe la 96-9 | non |

Ordre : la 96-1 part la première (kickoff du jour). Les 96-2, 96-3 et 96-4 sont indépendantes de la 96-1 et entre elles ; la 96-2 attend l'avis de l'agent du contributeur, la 96-3 l'entrée de l'Epic 70 dans `main` : **la 96-3 reste dans l'epic, mais sortira vers un epic ultérieur si l'Epic 70 n'est pas dans `main` à temps pour la coupure**. Pendant ces attentes, le travail passe à ce qui n'en dépend pas (§ *Communication*).

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 96 : début ».*

- **Périmètre et issues** : #1844 (le règlement d'un lot écrit le TTC exact au compte de banque, le fichier pain.001 débite le montant arrondi) ; #1850 (une réception bancaire écrite avant l'acceptation d'un versement de prestataire n'empêche pas une seconde écriture) ; #1828 (modification d'une facture client : réponse perdue annoncée en échec, puis « modifiée ailleurs ») ; #1856 (comptes bancaires : une relecture supplantée annonce « relecture impossible » à tort). Toutes P2, `bug`, milestone v0.26.0 (relevé par `gh issue view`, lecture seule, le 2026-12-07).
- **Fichiers et modules touchés** :
  - 96-1 (décision de Guy du 2026-12-07 : refuser la facture au total sous le centime dans un lot) : `crates/kesh-db/src/repositories/payment_batches.rs` (`validate_invoice_for_batch`), `frontend/src/lib/features/payment-batches/payment-batch-helpers.ts`, catalogues i18n des quatre locales, `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, `docs/api-external.md` ; `crates/kesh-payment/src/pain001/mod.rs` (`instructed_amount`) en lecture seule. **`supplier_invoices.rs` n'est plus touché.**
  - 96-2 (décision de Guy du 2026-12-08 : signaux gradués ; la story ne livre que le bleu, dans la revue des prestataires) : `crates/kesh-api/src/routes/provider_accept.rs` (chargement de la revue ; `write_provider_entry` intact), `crates/kesh-api/src/routes/stripe.rs` (si le champ s'y sert), `crates/kesh-db/src/repositories/reconciliation_link.rs`, `frontend/src/lib/features/provider/`, catalogues i18n, `docs/api-external.md`, manuel (`import-bancaire.tex`, `reconciliation-bancaire.tex`) ; `kesh-reconciliation` seulement si inévitable. Les niveaux jaune, orange et rouge vont en « Suites proposées » de la fiche (quatre issues à ouvrir).
  - 96-3 : `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `frontend/src/routes/(app)/invoices/[id]/edit/` (à confirmer), catalogues i18n ; motif de la 73-1c (`features/supplier-invoices`) et de la 75-2.
  - 96-4 : `frontend/src/routes/(app)/bank-accounts/+page.svelte` (`reload`, `resolveEditConflict`), test Vitest, manuel (chapitre *Comptes bancaires*) ; aucun catalogue i18n (remède D : bascules inactives pendant l'enregistrement).
- **Migration** : **aucune attendue** pour la 96-1, la 96-3 et la 96-4 ; la 96-2 est à établir à sa fiche. Si une migration apparaît, les obligations de § *Migration breaking policy* (P1 à P8), la sauvegarde d'avant la mise à jour et la recette de montée s'ajoutent à la fiche concernée, et la release devient `b` ; sinon la release est `c`. À contrôler au tag : la v0.26.0 peut porter d'autres epics prêts (Epics 90, 91, 95…), dont la migration éventuelle n'est pas celle-ci.
  - 96-8 (décision de Guy du 2026-12-08) : `crates/kesh-report/src/project_report.rs` (un prédicat), `crates/kesh-report/tests/project_return.rs`, `crates/kesh-api/tests/project_reports_e2e.rs`, `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` (R045, en commun avec la 77-13) ; recoupe l'Epic 92 (92-4) : aucun commit de l'Epic 92 sur ces fichiers, la 96-8 n'attend pas, la 92-4 reprendra le prédicat ; la 96-8 est la seconde arrivée sur R045 après la 77-13.
- **Contrat de l'API** : la 96-1 ajoute un cas d'échec par facture à `POST /payment-batches` (`SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME`, dans `failed[]`, 200) : ⚠️ à écrire aux notes de version, une facture autrefois acceptée dans un lot est refusée. La 96-2 ajoute un champ additif à la revue des prestataires (`c`, sans ⚠️ : plus aucun refus).
- **Release visée** : v0.26.0, avec les epics prêts à la coupure.
- **Dépendances** :
  - **dépend de** : la 96-3 dépend de l'entrée de l'Epic 70 dans `main` (la 70-1b modifie `InvoiceForm.svelte`, règle du 2026-12-04 : une fiche dont le code change dans un epic absent de `main` se valide après son entrée). **À vérifier au kickoff de la 96-3** : je n'ai pas trouvé l'Epic 70 dans `main` à ce jour (`git log origin/main`), sans avoir ouvert sa branche ;
  - la 96-2 dépend de l'avis de l'agent du contributeur (Epic 74 sur les prestataires ; Epics 81 à 88, TVA, dont la liste de fichiers communs nomme `provider_accept.rs`) ;
  - **ne bloque** aucun autre epic.
- **Recoupements de fichiers** (contrôle sur le code de `main`, pas sur les branches des autres : à refaire sur les branches poussées avant d'envoyer la synchro) :
  - **Contributeur, Epics 81 à 88 (TVA)** : sa liste nomme `supplier_invoices.rs`, `invoice_settlements_write.rs`, `journal_entries.rs` : **la 96-1 n'en touche plus aucun** (décision de Guy du 2026-12-07). `provider_accept.rs` et `stripe.rs` (96-2) recoupent sa liste : à lui signaler avant le développement.
  - **Epic 79** : la 79-1 touche `crates/kesh-payment/src/pain001/mod.rs` (`DbtrAgt`) ; la 96-1 le lit sans l'écrire.
  - **Epic 91** (menus, v0.26.0) : la 91-2 touche `features/bank-accounts` — même page que la 96-4, lignes distinctes ; le second arrivé résout.
  - **Epic 77** (manuels) : la 96-1 écrit dans le chapitre *Factures fournisseurs et paiements* ; partir de `main` après l'entrée de la 77-0 (déjà faite : les chapitres sont des fichiers séparés).
  - **Epics 90 et 95** : aucun fichier commun relevé, hors catalogues i18n et manuels (un bloc chacun).
- **Issues peu coûteuses des modules touchés** (§ *Cadence*) : aucune retenue au kickoff, pour qu'aucune ne soit traitée deux fois avec l'epic de nettoyage. **Question Q2.**
- **Story de solde** : 96-5, plafond d'issues fixé par le Project Lead (Q1).

## Décisions prises

*(aucune à ce jour pour cet epic ; l'orientation de Guy du 2026-12-07, ci-dessus, est un cadrage et non une décision de périmètre.)*

## Questions au Project Lead

- **Q1.** Plafond d'issues de la story de solde 96-5 (décision de Guy du 2026-11-14 : fixé au kickoff).
- **Q2.** Faut-il adjoindre à l'epic des issues P3 ou P4 sans risque des modules touchés (règle de § *Cadence*), ou les laisser toutes à l'epic de nettoyage ? Je n'en ai retenu aucune.
- **Q3.** La 96-2 se soumet à l'agent du contributeur avant sa fiche. Faut-il l'envoyer dès maintenant (le travail de la 96-1 n'en dépend pas), ou attendre la fin de la 96-1 ? Aucun courriel n'a été écrit.
- **Q4.** « Dépiler les bugs » : l'epic ne porte que les quatre P2 sortis de l'Epic 89. Souhaitez-vous qu'il en reçoive d'autres (P1 ouverts éventuels, autres P2) ? La borne de huit à dix stories laisse de la place ; rien n'a été ajouté sans votre accord.
