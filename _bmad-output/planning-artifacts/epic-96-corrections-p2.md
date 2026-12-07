# Epic 96 — Corrections P2 : règlement d'un lot, versement de prestataire, facture modifiée, comptes bancaires

*Créé le 2026-12-05 par la réduction de l'Epic 89 ; kickoff ouvert le 2026-12-07 (rédigé par l'orchestrateur, Opus 5.5).* Branche `epic/96-corrections-p2`, partie de `origin/main` à la v0.25.0 (`23537470a`) ; `main` porte depuis la refonte du site (`19a1a43ed`). Release visée : **v0.26.0** (milestone 15, échéance 2026-12-18), numéro **provisoire** jusqu'au tag. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Orientation de Guy du 2026-12-07** : « j'aimerais vraiment dépiler les bugs » ; la release n'a pas à être courte. L'epic reste pourtant sous la borne de durée de CLAUDE.md (§ *Numérotation des versions* : huit à dix stories au plus, une semaine environ) : il compte quatre corrections et la solde.

## Stories

Règle « une issue de comportement par story » (§ *Cadence*). Les quatre P2 viennent de l'Epic 89 (elles y portaient les numéros 89-2 à 89-5), sorties à la réduction du 2026-12-05. Les modules sont ceux du kickoff de l'Epic 89, **relevés à nouveau au code de `main` pour la 96-1** ; les trois autres lignes sont à confirmer à chaque fiche.

| Story | Ex- | Issue | Priorité | Modules (production) | Migration |
|---|---|---|---|---|---|
| 96-1-lot-reglement-arrondi | 89-2 | #1844 | P2 | `kesh-db` (`payment_batches.rs` : `confirm_batch` ; `supplier_invoices.rs` : `pay_in_tx_as` ; `errors.rs`), `kesh-api` (`errors.rs`), `kesh-i18n`, manuel | non attendue |
| 96-2-versement-prestataire-ecrit-deux-fois | 89-3 | #1850 | P2 | `kesh-reconciliation` (revue de prestataire), `kesh-db`, `kesh-api` (`provider_accept.rs`), `kesh-i18n`, manuel | à établir à la fiche |
| 96-3-facture-modification-reponse-perdue | 89-4 | #1828 | P2 | `frontend/src/lib/components/invoices` (`InvoiceForm`), `kesh-i18n` | non |
| 96-4-comptes-bancaires-relecture-perimee | 89-5 | #1856 | P2 | `frontend/src/lib/features/bank-accounts` (page `bank-accounts`) | non |
| 96-5-solde-dette-epic | — | — | — | dette des stories de l'epic ; plafond d'issues **à fixer par le Project Lead** (question Q1) | non |

Ordre : la 96-1 part la première (kickoff du jour). Les 96-2, 96-3 et 96-4 sont indépendantes de la 96-1 et entre elles ; la 96-2 attend l'avis de l'agent du contributeur, la 96-3 l'entrée de l'Epic 70 dans `main`. Pendant ces attentes, le travail passe à ce qui n'en dépend pas (§ *Communication*).

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 96 : début ».*

- **Périmètre et issues** : #1844 (le règlement d'un lot écrit le TTC exact au compte de banque, le fichier pain.001 débite le montant arrondi) ; #1850 (une réception bancaire écrite avant l'acceptation d'un versement de prestataire n'empêche pas une seconde écriture) ; #1828 (modification d'une facture client : réponse perdue annoncée en échec, puis « modifiée ailleurs ») ; #1856 (comptes bancaires : une relecture supplantée annonce « relecture impossible » à tort). Toutes P2, `bug`, milestone v0.26.0 (relevé par `gh issue view`, lecture seule, le 2026-12-07).
- **Fichiers et modules touchés** :
  - 96-1 (relevé au code de `main`, 2026-12-07) : `crates/kesh-db/src/repositories/payment_batches.rs` (`confirm_batch`, boucle d'étape (3)), `crates/kesh-db/src/repositories/supplier_invoices.rs` (`pay_in_tx` et `pay_in_tx_as`, étape (5) : lignes de l'écriture de règlement), `crates/kesh-db/src/repositories/company_invoice_settings.rs` (`rounding_account_for_write`, lecture seule), `crates/kesh-db/src/errors.rs` (`RoundingContext`), `crates/kesh-api/src/errors.rs` (message de `ROUNDING_ACCOUNT_NOT_CONFIGURED`), `crates/kesh-payment/src/pain001/mod.rs` (`instructed_amount`, lecture seule), catalogues i18n des quatre locales, `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` (deux passages qui disent aujourd'hui le défaut), `docs/api-external.md` si un code d'erreur change de portée.
  - 96-2 : `crates/kesh-api/src/routes/provider_accept.rs`, `crates/kesh-reconciliation/src/provider_review.rs` et `{paypal,wise,stripe}.rs`, `crates/kesh-db/src/repositories/provider_review.rs`, catalogues i18n, `docs/api-external.md`, manuel (chapitre *Réconciliation bancaire*).
  - 96-3 : `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `frontend/src/routes/(app)/invoices/[id]/edit/` (à confirmer), catalogues i18n ; motif de la 73-1c (`features/supplier-invoices`) et de la 75-2.
  - 96-4 : `frontend/src/routes/(app)/bank-accounts/+page.svelte` (`reload`, `resolveEditConflict`), test Vitest, manuel (chapitre *Comptes bancaires*) ; aucun catalogue i18n (remède D : bascules inactives pendant l'enregistrement).
- **Migration** : **aucune attendue** pour la 96-1, la 96-3 et la 96-4 ; la 96-2 est à établir à sa fiche. Si une migration apparaît, les obligations de § *Migration breaking policy* (P1 à P8), la sauvegarde d'avant la mise à jour et la recette de montée s'ajoutent à la fiche concernée, et la release devient `b` ; sinon la release est `c`. À contrôler au tag : la v0.26.0 peut porter d'autres epics prêts (Epics 90, 91, 95…), dont la migration éventuelle n'est pas celle-ci.
- **Contrat de l'API** : la 96-1 ne change aucune route ; elle peut rendre `ROUNDING_ACCOUNT_NOT_CONFIGURED` (code existant) à la confirmation d'un lot, ce qui refuse une confirmation autrefois acceptée dans un cas étroit (facture sous le centime) : ⚠️ à écrire en tête des notes de version si Guy retient ce remède (Q1 de la fiche). La 96-2 peut ajouter un refus (`c`).
- **Release visée** : v0.26.0, avec les epics prêts à la coupure.
- **Dépendances** :
  - **dépend de** : la 96-3 dépend de l'entrée de l'Epic 70 dans `main` (la 70-1b modifie `InvoiceForm.svelte`, règle du 2026-12-04 : une fiche dont le code change dans un epic absent de `main` se valide après son entrée). **À vérifier au kickoff de la 96-3** : je n'ai pas trouvé l'Epic 70 dans `main` à ce jour (`git log origin/main`), sans avoir ouvert sa branche ;
  - la 96-2 dépend de l'avis de l'agent du contributeur (Epic 74 sur les prestataires ; Epics 81 à 88, TVA, dont la liste de fichiers communs nomme `provider_accept.rs`) ;
  - **ne bloque** aucun autre epic.
- **Recoupements de fichiers** (contrôle sur le code de `main`, pas sur les branches des autres : à refaire sur les branches poussées avant d'envoyer la synchro) :
  - **Contributeur, Epics 81 à 88 (TVA)** : sa liste nomme `supplier_invoices.rs`, `invoice_settlements_write.rs`, `journal_entries.rs`. **La 96-1 touche `supplier_invoices.rs`** (`pay_in_tx_as`, étape (5)) : à signaler à son agent **avant le développement** de la 96-1. Même remarque pour `provider_accept.rs` (96-2).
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
