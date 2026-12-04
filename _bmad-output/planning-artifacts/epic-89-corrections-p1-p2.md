# Epic 89 — Corrections : le double virement (P1) et quatre P2

*Créé le 2026-12-04 au soir, sur le plan de la v0.25.0 approuvé par le Project Lead le 2026-12-04 (20:28) et son audit de l'interface (T1 : « les doubles virements doivent être impossibles »).* Branche `epic/89-corrections-p1-p2`, partie de `origin/main` à `895fa7357` (v0.24.0 et les règles du 2026-12-04). Release visée : **v0.25.0** (milestone 14, échéance 2026-12-11), numéro **provisoire** jusqu'au tag. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## Stories

Règle « une issue de comportement par story » (§ *Cadence*). Le plan en prévoyait six (#1873 et cinq P2) **plus** la story de solde, soit sept : la borne de six, story de solde comprise (§ *Numérotation des versions*), ne tient pas. **#1854 (taux de TVA d'un article remplacé sans avis) passe à l'Epic 90**, pour deux raisons : sa ligne (`frontend/src/routes/(app)/products/+page.svelte`, `openEdit`) est récrite par la 70-1b de l'Epic 70, pas encore dans `main` (une fiche dont le code change dans un epic absent de `main` se valide après son entrée, règle du 2026-12-04) ; et elle touche le choix du taux, domaine des epics TVA réservés au contributeur (81 à 88).

| Story | Issue | Priorité | Modules (production) |
|---|---|---|---|
| 89-1-lot-transmis-annulation | #1873 | **P1** | `kesh-db` (lots), `kesh-api`, `features/payment-batches`, `kesh-i18n` |
| 89-2-lot-reglement-arrondi | #1844 | P2 | `kesh-db` (lots), `kesh-core` ou `kesh-payment` (arrondi), `kesh-i18n` |
| 89-3-versement-prestataire-ecrit-deux-fois | #1850 | P2 | `kesh-reconciliation` (revue de prestataire), `kesh-db`, `kesh-api`, `kesh-i18n` |
| 89-4-facture-modification-reponse-perdue | #1828 | P2 | `components/invoices` (`InvoiceForm`), `kesh-i18n` |
| 89-5-comptes-bancaires-relecture-perimee | #1856 | P2 | `features/bank-accounts` (page `bank-accounts`), `kesh-i18n` |
| 89-6-solde-dette-epic | — | — | dette des stories de l'epic ; plafond à fixer par le Project Lead (proposé : 4 issues) |

La 89-1 part la première (P1). La 89-2 touche le même dépôt (`payment_batches.rs`) : elle se développe **après** la fusion de la 89-1 dans la branche d'epic. Les 89-3, 89-4 et 89-5 sont indépendantes.

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 89 : début ».*

- **Périmètre et issues** : #1873 (P1, un lot annulé alors que son fichier pain.001 est transmis laisse repartir les mêmes factures) ; #1844 (le règlement d'un lot écrit le TTC exact, le fichier débite le montant arrondi) ; #1850 (une réception bancaire écrite avant l'acceptation d'un versement de prestataire n'empêche pas une seconde écriture) ; #1828 (modification d'une facture client : réponse perdue annoncée en échec, puis « modifiée ailleurs ») ; #1856 (comptes bancaires : une relecture supplantée annonce « relecture impossible » à tort).
- **Modules et fichiers touchés** (relevés au code de `main`, à confirmer à chaque fiche) :
  - 89-1 : `crates/kesh-db/src/repositories/payment_batches.rs` (`cancel_batch` ~l. 718, garde `ALREADY_IN_GENERATED_BATCH` ~l. 449-461, `generate_pain001_xml` ~l. 880), `crates/kesh-db/src/errors.rs` (~l. 774), `crates/kesh-api/src/routes/payment_batches.rs` (~l. 272-280), `frontend/src/routes/(app)/payment-batches/[id]/+page.svelte` (`cancelBatch`, l. 55-63), `frontend/src/lib/features/payment-batches/`, catalogues i18n des quatre locales, `docs/manual/fr/` (chapitre *Factures fournisseurs et paiements*), `docs/api-external.md` si un refus neuf apparaît.
  - 89-2 : `crates/kesh-db/src/repositories/payment_batches.rs` (`confirm_batch`), `crates/kesh-payment/src/pain001/mod.rs` (lecture seule : `instructed_amount` de la 75-1), compte d'arrondi désigné (`company_invoice_settings`), manuel (même chapitre).
  - 89-3 : `crates/kesh-api/src/routes/provider_accept.rs`, `crates/kesh-reconciliation/src/provider_review.rs` et `{paypal,wise,stripe}.rs`, `crates/kesh-db/src/repositories/provider_review.rs`, catalogues i18n, `docs/api-external.md`, manuel (chapitre *Réconciliation bancaire*).
  - 89-4 : `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `frontend/src/routes/(app)/invoices/[id]/edit/` (à confirmer), catalogues i18n ; motif réemployé de la 73-1c (`features/supplier-invoices`) et de la 75-2.
  - 89-5 : `frontend/src/routes/(app)/bank-accounts/+page.svelte` (`reload`, `resolveEditConflict`), test Vitest, catalogues i18n si l'avis change ; manuel (chapitre *Comptes bancaires*, règle de l'avis de relecture, à vérifier).
- **Migration** : **éventuelle, à la 89-1 seulement**. La variante simple recommandée par l'audit (T1, approuvée) — demander à l'annulation si le fichier a été transmis, et refuser l'annulation dans ce cas — se fait **sans** migration ; tracer le téléchargement du fichier (ce que l'issue décrit comme attendu) demanderait une colonne. À trancher par le Project Lead à la fiche 89-1, en proposant d'abord la variante simple (règle « les cas rares s'écrivent, la variante la plus simple d'abord »). Si migration il y a, elle est additive et non breaking ; elle se regroupe avec celle de l'Epic 70 dans la v0.25.0 (release `b` de toute façon).
- **Contrat de l'API** : la 89-1 et la 89-3 peuvent ajouter un refus (code d'erreur neuf : ajout, `c`) ; aucune rupture attendue. Si la 89-1 refuse une annulation autrefois acceptée, c'est la correction d'un comportement dangereux : ⚠️ en tête des notes de version.
- **Release visée** : v0.25.0. La 89-1 étant un P1, elle peut justifier à elle seule une release dédiée si l'epic ne finit pas (§ *Cadence*) : sortir alors les P2 non clos vers un epic ultérieur.
- **Dépendances** : la 89-2 après la 89-1 (même fichier). L'epic ne dépend d'aucun epic absent de `main`. Ne bloque aucun autre epic.
- **Recoupements de fichiers** (contrôle du 2026-12-04, sur les branches poussées et le courriel de conception TVA du contributeur du 2026-12-03) :
  - **Contributeur, Epics 81 à 88 (TVA)** : leur liste de fichiers communs nomme `crates/kesh-api/src/routes/provider_accept.rs` — **la 89-3 le touche**. Elle touche aussi le domaine des prestataires que l'Epic 74 du contributeur vient de corriger (#1596, ordre direct ; #1850 est l'ordre inverse, relevé par son agent). **À soumettre à l'agent du contributeur avant la rédaction de la fiche** (règle du 2026-12-04 : le tri d'un epic de corrections lit les kickoffs des epics réservés et lui soumet sa liste). Aucune autre story ne touche ses fichiers (`vat_report.rs`, `period.rs`, `journal_entries.rs`, `invoices.rs`, `credit_notes.rs`, `invoice_settlements_write.rs`, `supplier_invoices.rs`, `vat_rates.rs`, `vat.rs`, `reports.rs`), sauf les catalogues i18n et les manuels (un bloc chacun).
  - **Epic 70 (prix datés, `epic/70-factures-recurrentes`)** : la 70-1b modifie `frontend/src/lib/components/invoices/InvoiceForm.svelte` — **la 89-4 aussi**. Pas de conflit de logique attendu (la 89-4 touche la gestion du 409 après envoi, la 70-1b le prix repris à la date), mais la 89-4 **se valide après l'entrée de l'Epic 70 dans `main`** ou sur la branche de release qui le porte (règle du 2026-12-04), et reprend alors `main`.
  - **Epic 79 (`epic/79-corrections-1211`)** : la 79-1 touche `crates/kesh-payment/src/pain001/mod.rs` (bloc `DbtrAgt`) et peut-être `payment_batches.rs` (~l. 892-960, lecture du compte débiteur). **La 89-1 et la 89-2 touchent `payment_batches.rs`** dans d'autres fonctions : pas de conflit de texte attendu ; le second arrivé résout. La 89-2 lit `pain001/mod.rs` sans l'écrire.
  - **Epic 77 (`epic/77-documentation-langage-clair`, la 77-0 entre dans `main` ce soir)** : la 77-0 découpe `docs/manual/fr/{user,admin}-manual.tex` en un fichier par chapitre (`docs/manual/fr/chapitres/…`, liste `docs/manual/chapitres.txt`). **Toutes les stories qui écrivent au manuel partent de `main` après l'entrée de la 77-0** ; sinon, report par la procédure « Reporter une branche » de `docs/manual/README.md` (`scripts/manuel-decoupe.py`). Le chapitre *Facturation* est déjà réécrit en langage clair (77-1a) : la 89-4 y écrit dans le style du guide de rédaction.
  - **Epic 90** : aucun fichier commun, hors catalogues i18n et manuels. **Epic 91** : la 91-2 touche `features/bank-accounts` (#1005, `maxlength` de la description) — même page que la 89-5, autres lignes ; le second arrivé résout.
- **Issues peu coûteuses des modules touchés** (§ *Cadence*) : aucune retenue au kickoff — les P3 et P4 sans risque de ces modules vont à l'Epic 91 (nettoyage), pour qu'aucune issue ne soit traitée deux fois.
- **Story de solde** : 89-6, plafond à fixer par le Project Lead.

## Décisions à prendre (Project Lead)

- **D1 (89-1)** : variante simple sans migration (question à l'annulation, refus si le fichier est transmis) ou traçage du téléchargement (migration additive) ; et ce que Kesh dit d'un lot dont le fichier a été téléchargé mais pas transmis.
- **D2 (89-2)** : écrire au compte de banque le montant débité, l'écart allant au compte d'arrondi, ou refuser au lot une facture dont le TTC a plus de deux décimales (l'issue propose les deux).
- **D3 (89-3)** : soumise d'abord à l'agent du contributeur (domaine des prestataires) ; refus ou proposition de rattachement.
