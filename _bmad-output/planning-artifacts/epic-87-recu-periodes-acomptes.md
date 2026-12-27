# Epic 87 — Contre-prestations reçues, périodes et acomptes

*Kickoff du 2026-12-10.* Ex-TVA-7 de la conception de la TVA opposable (numéro 87 de la suite TVA, Epics 81 à 88).
Branche `epic/tva-7-recu`, partie de la tête de `epic/tva-4-depots` (`75f6a73c5` : Epics 81, 82, 88-gels, une partie
de l'Epic 83, stories 84-1 à 84-5). **L'epic dépend de l'Epic 85** (documents codés, préparé en parallèle sur
`epic/tva-5-documents`) et de l'**Epic TVA-4b** (comptabiliser et payer, `epic/tva-4b-comptabiliser`) : ces deux
branches se reprennent dans celle-ci avant le développement des stories qui en dépendent. L'epic n'entre dans `main`
que terminé, après les Epics 84, 85 et TVA-4b, ou avec eux.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0, **§ 1.5** (contre-prestations
reçues, comptes différés), § 1.6, § 2.1 et **§ 2.3** (transition convenu ↔ reçu), § 3.1, § 3.2 (concordance : comptes
différés), **§ 3.3** (échéancier), § 6.3 (acomptes, `vat_instalments`), § 9, § 11 (risque 6 : le mode reçu touche les
chemins de règlement), § 12 section *TVA-7* — et ses notes de droit (art. 39 LTVA et art. 106-107 OTVA ; art. 35,
35a, 71, 72, 86, 86a, 87 LTVA ; Info TVA 15 ; art. 10 LTVA, seuil de libération). Les fiches recopient ce qu'elles en
retiennent : elles font foi pour le développement.

**Type de release** : `b` — **une migration** (DDL seul, non breaking, `kesh_version_min_required` inchangé) et
⚠️ **un changement de contrat de l'API** : **pour une date d'une année réglée en contre-prestations reçues**, l'écriture
d'une facture client, d'un avoir ou d'une facture fournisseur validés change (base et TVA en rôles différés, TVA sur
le compte différé), et l'écriture d'un règlement ou d'un paiement porte des lignes de transfert vers le compte de TVA.
Rien ne change pour une année en convenu (le cas de toutes les sociétés à la mise à jour : aucune année n'est en reçu
sans réglage explicite) — *nuancé le 2026-12-10 après les validations : même en convenu, `computedAmountDue` d'un décompte annuel devient le reste à payer après acomptes payés (87-5a) ; 87-3a ajoute `409 VAT_TRANSITION_POSTED_FOR_PIECE` et n'émet plus `TRANSITION_ENTRIES_NOT_PROPOSED` pour un changement de mode ; les refus neufs de 87-2a, 87-2b, 87-3a et 87-5a, les avertissements `VAT_CALENDAR_*`, `VAT_INSTALMENT*`, et les refus déjà connus qu'un règlement en reçu peut désormais rendre (`VAT_PERIOD_FILED`, `ACCOUNT_FROZEN`, `CONFIGURATION_REQUIRED`…) sont listés par 87-6 (AC-9, AC-11, AC-14, C-6-9)*. Routes neuves : acomptes, échéancier, transitions.

## Principes retenus de la conception

1. **Le grand livre reste la seule source** : en reçu, la TVA naît au paiement (art. 39 al. 2 LTVA) ; la validation
   écrit en rôles **différés** (`base_deferred`, `tax_deferred`, TVA sur un compte de rôle `VatPayableDeferred` ou
   `VatRecoverableDeferred`), que le formulaire ne compte jamais ; chaque règlement écrit, **dans son écriture même**,
   un transfert du compte différé vers le compte de TVA, par code, au **prorata** du montant réglé.
2. **L'arrondi du prorata se règle au dernier règlement** : le solde différé de la pièce revient à zéro (risque 6).
3. **Tous les chemins de règlement** : encaissement, solde (escompte, frais, perte), lot de paiement, règlement
   groupé, annulation de rapprochement ou de règlement, facture fournisseur — l'inventaire des sites est fermé par la
   fiche, chaque site résolu ou écrit comme angle mort.
4. **Une écriture de caisse ou de banque** (vente au comptant, import de prestataire) est datée du paiement : elle
   reste en rôles ordinaires.
5. **Les transitions se proposent** (art. 106 OTVA ; l'art. 107 en TDFN va à l'epic dédié aux transitions de méthode, hors epic) : Kesh calcule les corrections sur les
   créances et dettes ouvertes au 31 décembre, l'utilisateur confirme.
6. **L'échéancier signale**, il ne calcule pas l'intérêt moratoire (l'AFC le facture) ; le seuil de libération est
   averti, jamais imposé.
7. **Les acomptes facturés par l'AFC se saisissent**, se paient contre le compte de décompte par la proposition
   `vat_liability` de l'Epic TVA-4b, et s'imputent d'eux-mêmes sur le décompte annuel (solde du compte de décompte) ;
   Kesh avertit quand ils paraissent trop bas au regard de la révocation (Info TVA 15, ch. 2.1.5).
8. **Générique** : toutes les méthodes (reçu et TDFN combinés admis, art. 82 OTVA — la TDFN est branchée par l'Epic
   86), toutes les périodicités ; aucun code du jeu suisse en dur (genre, chiffre, juridiction, rôle de compte) ;
   signaler, jamais bloquer, sauf certitude.

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Migration** (87-5a, une seule, C-0-2) : `crates/kesh-db/migrations/20261219000001_vat_instalments.sql` (renommée à l'étape 0 du développement, ex-`20261216000001`) —
**`vat_instalments`** : `id`, `company_id`, `year` (année de TVA), `sequence` (1 à 3 ; un seul en TDFN), `due_date`,
`amount` (positif), `rf_reference` (même contrainte de forme que `vat_returns.rf_reference`), `payment_entry_id`
(clé étrangère vers `journal_entries`, `ON DELETE RESTRICT`), `note`, `version` (verrou optimiste), `created_at`,
`created_by`, `updated_at` ; unicité `(company_id, year, sequence)`. DDL seul.

**Rôles de ligne et de compte** (déclarés par l'Epic 81, aucune migration) : `vat_role` `base_deferred`,
`tax_deferred` ; rôles de compte `VatPayableDeferred`, `VatRecoverableDeferred` (non singletons). **Choix du compte
différé** (C-0-3) : le compte actif imputable de juridiction suisse qui porte le rôle ; aucun → `400
VAT_DEFERRED_ACCOUNT_MISSING` ; plusieurs → `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (refus de certitude, à la validation
d'une pièce d'une année en reçu).

**Transfert** (87-2a, 87-2b) : lignes en rôle `tax` avec `vat_base_amount` (part de base réglée), par code, du compte
différé vers le compte de TVA (conception § 1.5) ; pour un code **sans impôt** (exonéré, exclu, hors champ, taux nul),
reclassement de la base réglée sur le compte de la base (`base_deferred` vers `base`, deux lignes de même montant et de
sens contraire, C-0-4). Le calcul pur vit dans `kesh-core` : **`vat_received`** (choix des rôles et du compte à la validation, 87-1a) et
**`vat_transfert`** (prorata, dernier règlement, reclassement, réemployé par tous les chemins de règlement, 87-2a ;
C-2a-10). Types partagés : `RestesDifferes` (vide = aucune ligne différée, distinct d'un reste nul), `ComptesTva` (un compte
par rôle), `TransfertEcrit` ; `vat_transfert` existe à la fois en `kesh-core` (calcul pur) et en `kesh-db` (lecture et
écriture) — homonymie voulue.

**Routes** : `GET /api/v1/vat-calendar?year=` (échéancier, 87-4) ; `GET /api/v1/vat-transitions/{year}` (corrections
proposées au changement de mode, 87-3a) et `POST /api/v1/vat-transitions/{year}` (confirmation) ;
`GET|POST /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` (acomptes, 87-5a ; suppression refusée
s'il est payé). Le paiement d'un acompte passe par la proposition `vat_liability` du rapprochement (Epic TVA-4b,
tva4b-4), cible « acompte ».

**Refus** (codes stables, à préciser par les fiches) : `400 VAT_DEFERRED_ACCOUNT_MISSING`, `400
VAT_DEFERRED_ACCOUNT_AMBIGUOUS`, `409 VAT_TRANSITION_ALREADY_POSTED`, `409 VAT_INSTALMENT_PAID`, `404
VAT_INSTALMENT_NOT_FOUND` ; les refus des gels existants inchangés (`VAT_PERIOD_FILED`, `VAT_RETURN_FROZEN`, verrou de
période, exercice clos, `ACCOUNT_FROZEN`).

**Audit** : `vat_transition.posted`, `vat_instalment.created`, `vat_instalment.updated`, `vat_instalment.deleted`,
`vat_instalment.paid`, `vat_instalment.payment_cancelled`. La validation et les règlements gardent leurs actions
existantes (le détail des lignes différées y figure).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 87-1a — Reçu : validation en rôles différés, côté serveur | à la validation d'une facture client, d'un avoir et d'une facture fournisseur datés d'une année en reçu : base et TVA en rôles différés, TVA sur le compte différé (C-0-3) ; le formulaire et la concordance ne comptent pas les rôles différés (vérifié) ; refus ; `docs/api-external.md` | — | non (rôles déclarés par l'Epic 81) | Epic 85 (85-1, 85-4a, 85-5, 85-7a) |
| 87-1b — Reçu : les écrans | *Paramètres → TVA* : comptes différés montrés pour une année en reçu, avertissement s'il en manque ou s'il y en a plusieurs ; factures, avoirs, factures fournisseur : mention « TVA due au paiement » pour une pièce d'une année en reçu ; manuel ; captures ; E2E | — | non | 87-1a |
| 87-2a — Reçu : transfert au règlement des factures client | prorata par code à chaque règlement (encaissement, rapprochement, règlement groupé), solde (escompte, frais, perte : ventilation par code de l'Epic 85, 85-5), avoir imputé ; annulation d'un règlement ou d'un rapprochement (transfert inversé) ; arrondi au dernier règlement ; inventaire fermé des sites | — | non | 87-1a, 85-5 |
| 87-2b — Reçu : transfert au paiement des factures fournisseur | même mécanique pour les paiements fournisseur (rapprochement, lot de paiement, paiement marqué) et leurs annulations ; inventaire fermé des sites | — | non | 87-2a, 85-7a |
| 87-3a — Transition convenu ↔ reçu et concordance des comptes différés, côté serveur | corrections de l'art. 106 OTVA proposées sur les créances et dettes ouvertes au 31 décembre (route, calcul pur, écriture confirmée, une seule fois) ; concordance : solde des comptes différés rapproché des créances et dettes ouvertes (conception § 3.2) ; le formulaire, le XML (`formOfReporting = 2`) et le dépôt servent le reçu (levée de `ConsiderationNotServed`, C-0-10) | — | non | 87-2b |
| 87-3b — Transition et concordance des comptes différés, l'écran | proposition montrée au changement de mode de l'année (réglages) et depuis l'écran du décompte, confirmation ; écart des comptes différés à l'écran de concordance ; manuel ; captures ; E2E | — | non | 87-3a |
| 87-4 — Échéancier | route et écran : remise et paiement de chaque période (60 jours, art. 71 et 86), décompte annuel (fin février), corrections de l'exercice (période du 180e jour, finalisation au 240e, art. 72), acomptes (art. 86a) ; intérêt moratoire signalé avec sa date de départ ; seuil de libération averti (art. 10) ; manuel ; captures | — | non | TVA-4 (84-3a) |
| 87-5a — Acomptes, côté serveur | migration de l'epic (`vat_instalments`) ; routes des acomptes (saisie, modification, suppression d'un acompte non payé) ; cible « acompte » de la proposition `vat_liability` (Epic TVA-4b) ; `payment_entry_id` ; imputation : reste à payer du décompte annuel ; avertissement de révocation (moins de 50 % de l'impôt, 35 % en TDFN) ; audit ; RBAC | — | **oui** | 87-4, tva4b-4 |
| 87-5b — Acomptes, l'écran | liste et saisie des acomptes de l'année, statut payé, proposition au rapprochement, reste à payer à l'écran du décompte annuel, avertissement de révocation ; manuel ; captures ; E2E | — | non | 87-5a, tva4b-5, tva4b-6 |
| 87-6 — Solde | dette des stories (plafond ci-dessous) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | — | non | toutes |
| 87-6a1 — Solde, serveur et tests (découpée le 2026-12-24) | reprises de code et de test de l'epic ; signalement `redeferral_required` d'une pièce à re-différer (P1, la correction automatique va à 87-7) ; avertissement `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` à l'annulation d'un règlement client et à la validation ; preuve du chemin de fin d'assujettissement (A-1) ; textes du différé incohérent | — | non | toutes les stories précédentes |
| 87-6a2 — Solde, écrans (découpée le 2026-12-24) | écrans du signalement, de l'avertissement et des textes de 87-6a1 ; les trois issues du plafond | — | non | 87-6a1 |
| 87-6b — Solde, textes (découpée le 2026-12-24) | manuel, `docs/api-external.md`, pages publiques, notes de version, limites connues ; tests dépendants de la date du jour ; en dernier | — | non | 87-6a1, 87-6a2, 87-6c |
| 87-6c — Avertissement au dé-rapprochement et à l'annulation d'un paiement fournisseur (ajoutée le 2026-12-25) | l'avertissement `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` (montant de TVA remis au différé, déclaré à la période du règlement suivant, sans correction à la main — texte de 87-6a1, `a7272e08e`) rendu et affiché aussi au dé-rapprochement d'un règlement et à l'annulation d'un paiement fournisseur, comme à l'annulation d'un règlement client (87-6a1, 87-6a2) ; serveur puis écran, un e2e par geste ; décision de l'orchestrateur : manque de notre propre fonction, corrigé dans l'epic et non en issue | — | non | 87-6a1, 87-6a2 |
| 87-7 — Pièces déjà transitionnées : re-différer, avoir, escompte (**scindée le 2026-12-26**, dans l'ordre de développement, **en 87-7a** — contre-passer une transition, à sa date, avec avertissement —, **87-7c** — opération datée d'avant la transition —, **87-7b1** — re-différer — **et 87-7b2** — escompte, perte, avoir —, toutes quatre `done` ; règles Q-7a-1, Q-7c-1 et celles de 87-7b (Q-7b-1, Q-7b-2, Q-7b2-1, Q-7b2-2) **confirmées le 2026-12-26** ; **P1**, ajoutée le 2026-12-23, objet élargi le 2026-12-24 ; **planifiée juste après la release de l'Epic 87**) | re-différer une pièce écrite en reçu, transitionnée reçu → convenu, encore ouverte à la transition convenu → reçu suivante (87-6a1 la **signale** seulement : `redeferral_required`) ; règle de l'avoir d'une pièce dont la transition de l'art. 106 OTVA est vivante (ex-D-16 de 87-3a ; **tranchée le 2026-12-25, C-0-30 : l'avoir est autorisé et corrige le compte où la TVA se trouve réellement**) ; escompte, perte et solde d'une pièce déjà transitionnée ; **avertissement confirmé avant la contre-passation d'une transition après un règlement** (TVA déclarée deux fois ou perdue ; cas 2 de l'issue 4 scindé en P1, décision de l'orchestrateur du 2026-12-25) ; part de la « Table des états d'une pièce et des gestes » de la fiche 87-3a | — | non | 87-3a, 87-6a1 |
| 87-9 — Règlement fournisseur simultané à une transition (ajoutée le 2026-12-26, #2267) | un lot, un règlement groupé ou un rapprochement qui règle une facture fournisseur pendant qu'une transition se passe ou se contre-passe est refusé et se refait | — | non | 87-7a, 87-7c |
| 87-8 — Prévenir avant de valider une facture dont la TVA sort des réglages (ajoutée le 2026-12-26, #2255) | avis à confirmer à la validation : TVA facturée hors inscription, ou année non réglée ; `acknowledgeVatStatus`, `VAT_STATUS_TO_CONFIRM` ; quatre langues, manuel | — | non | 87-7a |

**Dix stories**, solde compris, plus **87-7 en backlog** (repli de la revue de 87-3a, 2026-12-23 : la règle de l'avoir sous transition vivante a recyclé ses défauts de P2 à P5, elle sort de 87-3a ; décision de l'orchestrateur) : la borne du lot de travail (dix au plus) ; la conception en prévoyait six, le découpage
préventif serveur puis écran (et client puis fournisseur pour le transfert) est fait au kickoff ; aucune fiche ne se
découpe davantage sans accord de l'orchestrateur. Epic de fonctionnalité nouvelle, au-delà de la borne de six,
déclaré au kickoff.

**Ordre de développement** : 87-4 peut partir le premier (il dépend de l'Epic 84 et, depuis l'étape 0 du développement, du paiement de l'Epic 104 : `paiement_tva`, `vat_payment`) ; puis, après la reprise de
l'Epic 85 : 87-1a, 87-1b, 87-2a, 87-2b, 87-3a, 87-3b ; après la reprise de l'Epic TVA-4b : 87-5a, 87-5b ; 87-6.

**Hors epic** (2026-12-17, décision de l'orchestrateur) : les **transitions de méthode** (art. 79, 81 et 107 OTVA ; ex-86-8,
sortie de l'Epic 86) vont à un **petit epic dédié, après les Epics 86 et 87** ; pas de story 87-3c. D'ici là, 87-3a ne
sert le reçu qu'en méthode effective, la TDFN en reçu garde le refus `ConsiderationNotServed`, et le point d'entrée de
la transition de méthode porte un nom sans numéro d'epic.

**Migration renommée** (2026-12-17) : `20261219000001_vat_instalments.sql` (au lieu de `20261216000001`), postérieure aux
migrations des Epics 85 (`20261214000001`, `20261217000001`), 104 (`20261215000001`) et 86 (`20261218000001`).

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic. Les LOW de revue dans le périmètre se corrigent dans la story
(règle du mainteneur du 2026-11-27) ; le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff (pas d'accès à GitHub pour ce travail) ; demandée au mainteneur dans le message de
début. Si elle arrive, 87-6 en prend une ou deux parmi les P3 et P4 des règlements, du rapprochement ou des écrans de
TVA.

## Interfaces avec les autres epics (déclarées au kickoff, recontrôlées à l'étape 0 de chaque story)

- **Epic 85** (documents codés, fiches en préparation) — ce que cet epic en attend : la validation d'une facture
  client, d'un avoir et d'une facture fournisseur écrit des **lignes codées** (`vat_code_id`, `vat_role`, `vat_group`,
  une ligne de TVA par code liée à sa base) par **une** fonction de génération partagée, où 87-1a branche le choix des
  rôles et du compte selon le mode de l'année ; la ventilation des soldes **par code** (`write_off_vat`, 85-5) ; les
  colonnes `prices_include_vat` et `vat_code_id` des documents ; le compte de TVA relu par l'avoir sur l'écriture de
  vente (85-1, #525) — en reçu, l'avoir d'une facture non réglée relit le compte **différé**. **Réalignement du 2026-12-10** (fichier `epic-85-documents-codes.md` lu après ce kickoff) : numéros de l'Epic 85 —
  85-1 avoir et solde sur le compte de la vente, 85-2 migration (`20261214000001_vat_documents.sql`), 85-3 pied,
  85-4a factures client codées, 85-5 diminutions (avoirs, soldes par code), 85-7a factures fournisseur codées ; une
  année en reçu y garde l'écriture actuelle, sans code, avec `VAT_DOCUMENT_NOT_CODED` (son C-0-4) : 87-1a lève cette
  exception pour le reçu. Si l'Epic 85 nomme ou
  découpe autrement, la fiche se réaligne à l'étape 0 et l'écrit au Change Log.
- **Epic TVA-4b** : proposition `vat_liability` du rapprochement (cible générique, tva4b-4), compte de décompte
  (`VatSettlement`), écran du décompte (tva4b-5) où s'affiche le reste à payer.
- **Epic 84** : périodes déposées et leur gel (`VAT_PERIOD_FILED`) — un transfert daté d'une période déposée est refusé
  comme toute ligne codée ; un règlement dans une période déposée rouverte suit la règle de la réouverture ; dates
  limites de la concordance annuelle (84-5), réemployées par l'échéancier.
- **Epic 83** : le formulaire (83-1) compte les lignes `tax` avec `vat_base_amount` (vérifier qu'il compte la base des
  lignes de transfert au chiffre 200 et au 3xx) et ignore les rôles différés ; la concordance (83-3a).
- **Epic 86** (TDFN) : reçu et TDFN combinés — la TDFN n'a pas de ligne de TVA ; le reclassement de la base (C-0-4) en
  reçu sert aussi à la TDFN ; l'art. 107 OTVA (transition en TDFN) va à l'epic dédié aux transitions de méthode
  (hors epic) ; 87-3a lui laisse un point d'entrée nommé sans numéro d'epic (`transition_de_methode`, C-3a-18) ; la TDFN
  en reçu reste refusée (`ConsiderationNotServed`).

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md`, inventaire du `.keshbackup` | 87-5a | 84, 85, 86, TVA-4b ; compteurs recomptés après fusion |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements_write,grouped_settlements}.rs` | 87-1a, 87-2a | 85 ; 54, 67, 70, 72 ; ventes externes par API |
| `crates/kesh-db/src/repositories/supplier_invoices.rs`, paiements et lots (`pain.001`) | 87-1a, 87-2b | 85 |
| `crates/kesh-core/src/accounting/` (génération des lignes codées, transfert, transition, échéancier) | 87-1a, 87-2a, 87-3a, 87-4 | 85, 86, 83, 84 |
| rapprochement (`kesh-reconciliation`, `repositories/reconciliation.rs`, annulation) | 87-2a, 87-2b, 87-5a | TVA-4b, 74 |
| `crates/kesh-db/src/repositories/vat_form.rs` (lecture des lignes codées), `crates/kesh-api/tests/services_motif.rs` | 87-4 | 83, 84 |
| `crates/kesh-api/src/services/{paiement_tva,depots_tva,concordance_annuelle,formulaire_tva}.rs`, `crates/kesh-api/src/routes/vat_returns.rs`, `crates/kesh-db/src/repositories/account_balances.rs` | 87-4, 87-5a | 104, 84 |
| `crates/kesh-api/tests/{vat_form_e2e,vat_concordance_e2e}.rs`, `crates/kesh-api/src/services/{vat_xml_tests,concordance_tva}.rs`, `crates/kesh-core/src/accounting/{vat_form,vat_settings}.rs` | 87-3a | 83, 84, 81 |
| `crates/kesh-db/src/repositories/invoice_settlements.rs`, `crates/kesh-api/src/errors.rs`, `frontend/…/invoice-cancel.ts` | 87-2a, 87-2b | 85, 54, 67 |
| `frontend/…/failed-proposal-label.ts`, `VatConcordanceSection.svelte`, `vat-concordance.types.ts`, `vat-settings/vat-settings-labels.ts` | 87-2a, 87-2b, 87-3b (et l'epic dédié aux transitions de méthode) | Epic 104 (104-2, 104-4, 104-6) |
| `crates/kesh-api/src/lib.rs` (registres), `audit_route_registry.rs`, `audit_labels.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs` | 87-3a, 87-4, 87-5a | 84, TVA-4b |
| `frontend/src/routes/(app)/settings/` (TVA), écrans de facture, d'avoir et de facture fournisseur, écran du décompte, concordance | 87-1b, 87-3b, 87-4, 87-5b | 85, TVA-4b, 84, 88 (8.3) |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/…` (chapitre TVA), `docs/api-external.md` | toutes | tous ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* En tête : ⚠️ sauvegarde complète avant la mise
à jour (migration) ; ⚠️ changement de contrat de l'API pour les années réglées en contre-prestations reçues (écritures
de validation et de règlement) ; rien ne change en convenu.

*(Assemblées le 2026-12-25 par la story de solde des textes, depuis les fiches de l'epic ; texte prêt pour
`CHANGELOG.md`, qui n'est pas écrit ici. « Release de l'Epic 87 » se remplace au tag par le
numéro de version.)*

⚠️ **Sauvegarde complète avant la mise à jour** — la base, un `.keshbackup` et le dossier des documents. La release porte
une migration, `20261219000001_vat_instalments` : une table neuve, celle des acomptes de TVA, de structure seule, sans
relever `kesh_version_min_required` (qui reste à 0.17.6). Le retour à la version précédente passe par cette sauvegarde :
l'image précédente ne démarre pas sur une base migrée. Une sauvegarde d'avant la mise à jour se réimporte, sans acompte.

⚠️ **Factures déjà écrites sans code TVA** — jusqu'à la 0.30.0, une facture client ou fournisseur datée d'une année en
contre-prestations reçues s'écrivait sans code TVA. La release sert le décompte de cette
année, mais ne réécrit aucune facture : celles d'avant n'y sont **pas comptées**. L'écran *Décompte TVA* les liste, période
par période, sans bloquer le dépôt (`uncodedDocuments` à `GET /vat-periods/{year}/{period}/form`, ajout, omis quand il
est vide). À corriger avant de déposer : repasser en brouillon et revalider une facture ni réglée ni envoyée ; sinon,
passer l'écriture de régularisation donnée au manuel d'administration, « Passer à la 0.32.0 ».

⚠️ **Changement du contrat de l'API pour les années réglées en contre-prestations reçues** (méthode effective) : la
validation d'une facture client, d'un avoir et d'une facture fournisseur écrit la base et la TVA en attente
(`base_deferred`, `tax_deferred`) sur le compte actif, imputable, en CHF, qui porte le rôle *TVA due sur créances
ouvertes* (ou *Impôt préalable sur dettes ouvertes*) ; le règlement, le solde, le rapprochement et le paiement de ces
pièces écrivent le transfert de leur TVA. Refus neufs : `400 VAT_DEFERRED_ACCOUNT_MISSING`, `400
VAT_DEFERRED_ACCOUNT_AMBIGUOUS`, `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, `409 SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`.
Refus déjà connus qu'un règlement, un paiement ou leur annulation peut désormais rendre : `VAT_PERIOD_FILED`,
`ACCOUNT_FROZEN`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD` et `VAT_TAX_LINE_NOT_ALLOWED` (facture en
attente dans une année en TDFN ou au taux forfaitaire, `details.reason = "deferred_document"`), `CONFIGURATION_REQUIRED`,
`DESIGNATED_ACCOUNT_WRONG_TYPE`, `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (valeurs `vat_recoverable` et `vat_payable`
de `details.role`), `INACTIVE_OR_INVALID_ACCOUNTS` (compte différé archivé) ; et, pour l'avoir d'une vente en reçu,
`ACCOUNT_ARCHIVED`. Le formulaire, la liste des périodes, le XML et le dépôt servent désormais une année en
contre-prestations reçues en méthode effective ; restent refusées `VAT_FORM_UNAVAILABLE` une année au taux forfaitaire
(`reason = method_not_served`) et une année en TDFN selon les contre-prestations reçues (`consideration_not_served`). **Aucune écriture ne change en
contre-prestations convenues**, le cas de toutes les sociétés à la mise à jour.

⚠️ **Changements du contrat de l'API indépendants du mode** : le `computedAmountDue` du décompte initial d'une année
annuelle dont des acomptes sont payés devient le reste à payer, et son échéance et son statut de paiement
(`paymentDueDate`, `paymentStatus`, `interestFrom`, tant que le montant à payer n'est pas confirmé) se jugent sur ce reste,
comme la notice `VAT_AMOUNT_DUE_DIFFERS` (un rectificatif garde le total de sa période) ; `409
VAT_TRANSITION_POSTED_FOR_PIECE` sur la dévalidation, l'annulation et le repassage en brouillon d'une pièce
transitionnée, et sur l'avoir daté d'avant la transition ou que Kesh écrirait sans code TVA ; `409 VAT_TRANSITION_ENTRY` sur la modification d'une écriture de
transition ; le même `409 VAT_TRANSITION_POSTED_FOR_PIECE` (avec `pieceLabel` et `notBefore`) sur un règlement, un solde
(escompte, perte), un paiement ou un rapprochement daté d'avant la dernière transition de sa facture, `failed[]` au
rapprochement ; `409 VAT_TRANSITION_ENTRY_SETTLED` à la contre-passation d'une écriture de transition dont la facture a
été réglée, soldée, annulée ou reprise depuis, levé par `{ "acknowledgeSettledTransition": true }` ; l'avertissement
`TRANSITION_ENTRIES_NOT_PROPOSED` n'est plus émis pour un changement de mode entre deux
années en méthode effective ; la confirmation d'une transition incrémente la `version` des pièces corrigées ; au
rapprochement bancaire, un acompte de TVA est une cible payable de plus (`vatLiability.target.kind` : valeur neuve
`vat_instalment`), et **`vatLiability.vatReturn` vaut alors `null`** (`vatInstalment` porte l'acompte) : un client qui le
lisait toujours, ou énumérait `kind`, s'adapte ; `cancelBlockedBy` prend des valeurs neuves
(`SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER`, `VAT_TRANSITION_POSTED_FOR_PIECE`, `VAT_TRANSITION_REVERSED_FOR_PIECE`) ; `POST
/payment-batches/{id}/confirm` refuse le lot **en entier** quand la TVA en attente d'une de ses factures ne peut pas être
transférée à la date du paiement (codes ci-dessus).

**Ajouté**
- **Contre-prestations reçues** : une année réglée ainsi écrit la TVA de ses pièces en attente jusqu'au paiement, qui la
  fait naître ; les réglages de TVA montrent les comptes différés retenus et avertissent s'il en manque ou s'il y en a
  plusieurs ; les factures, avoirs et factures fournisseur d'une telle année le disent d'une mention (les PDF émis ne la
  portent pas).
- **Changement de mode de décompte** : Kesh propose les corrections de l'art. 106 OTVA sur les créances et les dettes
  ouvertes au 31 décembre, pièce par pièce, et les écrit une fois, au 1er janvier, quand vous les confirmez ; la
  concordance de la TVA rapproche le solde des comptes différés des pièces ouvertes et signale une transition à passer.
- **Transition confirmée en retard** : elle corrige les pièces encore dues à la fin de la première période, et ajoute une
  **régularisation** à la date de chaque règlement, solde ou avoir postérieur ; chaque période porte ce qu'elle aurait
  porté si la transition avait été confirmée le 1er janvier. Annuler un tel règlement contre-passe sa régularisation.
- **Échéancier de la TVA** (*Mensuel → Échéancier TVA*) : les échéances de remise et de paiement de chaque période, les
  corrections de l'exercice et les acomptes du décompte annuel, avec leur statut ; Kesh dit depuis quand l'intérêt
  moratoire court, sans le calculer, et avertit quand le chiffre d'affaires approché franchit le seuil de libération.
- **Acomptes du décompte annuel** : saisie, modification et suppression des acomptes facturés par l'AFC ; leur paiement
  est proposé au rapprochement bancaire, et l'écart entre le montant payé et l'acompte s'y montre ; le décompte annuel
  montre le reste à payer, et Kesh avertit quand les acomptes paraissent trop bas (moins de 50 % de l'impôt, 35 % en
  TDFN).
- **API** : routes `GET /api/v1/vat-calendar`, `GET|POST /api/v1/vat-transitions/{year}`, `GET|POST
  /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` ; sur une transition, `regularizations` par pièce et
  `regularizationTotals`, et `409 VAT_TRANSITION_OUT_OF_ORDER` quand deux transitions qui ont une pièce commune se
  confirment dans le désordre ; avertissements `VAT_TRANSITION_REGULARIZATION_REVERSED` (la régularisation du règlement
  annulé est contre-passée avec lui) et `VAT_TRANSITION_TO_RECONFIRM` (la part rouverte n'est pas corrigée : contre-passer
  la transition, puis la confirmer de nouveau) ; `deferredAccounts` de `GET /vat-settings` ;
  cible `kind: "vat_instalment"` du rapprochement ; `warnings` (avec `details.side`) à l'annulation d'un règlement client, au dé-rapprochement,
  à l'annulation du paiement d'une facture fournisseur et à la validation ; l'écart
  `remaining_after_transition` de la concordance.

**Modifié**
- *Paramètres → TVA* : la création et la modification d'une année s'ouvrent dans un panneau de la page.
- Le détail d'une écriture distingue les lignes de TVA et de base différées ; la fenêtre des attributs d'une écriture de
  transition ne propose plus de corriger le code TVA.
- La version remplacée d'un décompte annuel dit que la différence du rectificatif se paie à part.
- Les messages de la transition, des comptes différés manquants ou en double et des acomptes disent plus exactement la
  cause et le geste ; le manuel et les pages de présentation disent que le décompte selon les contre-prestations reçues
  est servi en méthode effective, et nomment ses limites.
- Le texte de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` change (le code non).

**Corrigé**
- Le refus d'un règlement dont le différé de TVA ne se solde pas dit la cause précise et le remède, motif par motif.
- **Changements de mode de TVA successifs** : une facture déjà passée par une transition et encore ouverte est reprise à
  la suivante. Sa TVA revient en attente et se déclare au paiement. (#2252, en partie)
- Annuler un encaissement d'avant le passage aux contre-prestations convenues, ou valider après lui une pièce de l'année
  en reçu, remet sa TVA au compte différé, où le décompte ne la compte qu'au règlement suivant de la pièce : Kesh le dit
  au moment du geste, sur la fiche de la facture, et la concordance de l'année le montre.
- Dé-rapprocher un règlement ou annuler le paiement d'une facture fournisseur après le passage aux contre-prestations
  convenues avertit de même, sur la fiche ou dans le détail de l'import bancaire ; pour une facture fournisseur,
  l'avertissement nomme l'impôt préalable ou l'impôt sur les acquisitions (les deux pour une acquisition dont
  l'impôt préalable est déductible, aussi à la validation).
- Saisie d'un acompte : le refus d'échéance disparaît quand l'échéance proposée change, et le bouton *Enregistrer* ne se
  déplace plus.

**Sécurité**
- Rien de propre à cette release.

**Limites connues**
- Une facture dont la TVA est sur un compte qui n'a plus le rôle de TVA empêche de confirmer la transition ; Kesh nomme
  le compte et le geste.
- L'escompte, la perte ou l'avoir d'une facture reprise par une transition est refusé si la TVA d'un même code est sur
  deux comptes de TVA ; si son compte n'a plus le rôle de TVA, il est refusé ou s'écrit sans code TVA, avec un
  avertissement : rendre d'abord ce rôle au compte.
- **Fin de l'assujettissement avec des factures ouvertes** : un encaissement ou un paiement daté après la fin est refusé.
  Contournement : avant le dépôt du dernier décompte, régler chaque facture ouverte pour tout son reste dû, par compte
  interne, au dernier jour assujetti, sur un compte de bilan créé pour cela (une créance pour les clients, une dette pour
  les fournisseurs), puis passer l'écriture banque contre ce compte quand l'argent arrive ou part ; fermé si les
  écritures sont verrouillées à cette date ou si le dernier décompte est déposé (le rectifier) (#2256).
- Une créance ainsi réglée et jamais encaissée : Kesh n'écrit aucune perte, et après la fin de l'assujettissement aucune
  période ne porte la correction ; à faire vérifier (#2256).
- La TVA remise au compte différé par une annulation, un dé-rapprochement ou une validation après une transition vers
  le convenu n'est pas comptée à la période
  de la transition, mais à celle du règlement suivant ; l'écart de la concordance s'efface à ce règlement (#2257).
- Aucun avertissement quand la transition de l'année a été confirmée sans écriture : la concordance signale la
  transition à passer (#2257).
- Une facture en attente réglée dans une année en TDFN ou au taux forfaitaire est refusée, un lot de paiement qui la
  contient aussi (en entier) ; même contournement que ci-dessus, au plus tard le 31 décembre de la dernière année en
  méthode effective, la facture sortie d'abord de son lot ; la TDFN et le taux
  forfaitaire en contre-prestations reçues, et les transitions de méthode (art. 79, 81 et 107 OTVA), ne sont pas servis (#2254).
- Kesh ne calcule pas l'intérêt moratoire.

## Décisions du mainteneur

- Conception (2026-12-03) et décisions transmises : conception générique, réglée par année ; le code TVA est copié sur
  la ligne ; un décompte déposé gèle ses écritures ; le reçu passe par des rôles différés ; signaler, jamais bloquer,
  sauf certitude.

## Choix du kickoff (orchestrateur)

Au registre `_bmad-output/implementation-artifacts/epic-87-choix-autonomes.md` : C-0-1 à C-0-9, questions Q-0-1 à
Q-0-5.
