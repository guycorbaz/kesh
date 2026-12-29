# Story 116-2c : un loyer payé par un client connu autre que le locataire se confirme

Status: draft

*Rédigée le 2026-12-29 sur `integration/loyers-0320` à `260c916cd`, code relu à cette tête : les numéros de ligne sont les
siens. Née de la question laissée « En attente de décision » par la fiche 116-2b (passe 1 de revue).*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : celle des loyers, **v0.33.0** dans les documents de la branche (numéro provisoire).
Branche : `story/116-2c-loyer-paye-par-un-tiers`. **Aucune migration. Aucune règle comptable ne change.**
Dépend de : 116-2b, 116-3, 116-6 (toutes dans la branche d'intégration). Bloque : rien.

## Ce qui est décidé

- **D1** (Guy, 2026-12-29) — Quand un paiement au montant exact d'un loyer vient d'un client **connu** qui n'est pas le
  locataire, Kesh propose le loyer mais demande une confirmation, y compris quand c'est un conjoint qui paie.

**Choix de rédaction, que Guy peut défaire** :

- **O1** — « Connu » : le nom du payeur correspond, ferme **ou** douteux (règle de la 116-6), à un contact de la société coché
  *Client*, **actif ou archivé**. Un ancien locataire archivé dont l'ordre permanent court encore est le cas le plus utile.
- **O2** — Un **cotitulaire** du bail (`lease_parties.role = 'tenant'`) n'est pas un tiers : reconnu par un nom **ferme**, il ne
  demande rien. Conjoint, garant et occupant sont des tiers.
- **O3** — La règle vaut pour les loyers établis depuis un bail (`lease_kind = 'rent'`), non pour un décompte de charges ni une
  facture ordinaire.

## Story

En tant que bailleur,
je veux confirmer un loyer que paie un autre de mes clients,
afin de ne pas solder la dette de l'un avec l'argent de l'autre.

## État des lieux (lu au code)

- **Le cas passe aujourd'hui sans geste.** Dans `row_review` (`crates/kesh-api/src/routes/reconciliation.rs:577-607`), un loyer
  candidat au seul montant, seul au meilleur rang ou à égalité avec d'autres loyers du même bail et du même client, et échu
  depuis 30 jours au plus, tombe dans le dernier `else` : `review` vaut `null`.
- **Le payeur n'est comparé qu'aux clients des factures lues pour la transaction** (`get_proposals`, contacts chargés à
  `:2059-2087`). Kesh ne sait donc pas qu'un payeur est un autre client si celui-ci n'a pas de facture candidate.
  **Une raison de plus ne suffit pas : il faut lire les noms des clients de la société.**
- **Reconnaissance par le nom seul** : `payer_name_score` (`crates/kesh-reconciliation/src/matching.rs:579`), `1.0` ferme,
  `0.5` douteux. `counterparty_iban` est gardé avec la transaction, mais le rapprochement ne le lit pas, et la fiche d'un
  contact n'a pas d'IBAN.
- **Les personnes du bail ne sont pas lues** par le rapprochement (116-3, AC-6). Cette story lit les seuls cotitulaires,
  pour ne **pas** demander.
- **Référence QR ou numéro complet** (`reference_score == 1.0`) : `designated`, aucune confirmation. Inchangé.
- **Le serveur ne refuse pas une ligne non confirmée**, quelle que soit la raison : `POST /reconciliation/accept` exécute la
  facture nommée (116-6, AC-9 ; doc-comment `:575-576`). Seul l'écran retient le lot (`awaitingGesture`, `row-review.ts`). Le
  guide de l'API le dit (`docs/api-external.md:2206`). Aucun outil MCP ne touche au rapprochement (`crates/kesh-api/src/mcp`).
- **Écran** : `reviewReasonText` (`ReconciliationProposals.svelte:793-824`) rend la phrase du **nom douteux** pour toute raison
  de confirmation qu'il ne connaît pas.

## Critères d'acceptation

1. **AC-1 — La règle.** Si la première candidate est un loyer que ni la référence QR, ni le numéro complet, ni le nom de son
   client, même douteux, ne désigne, et que le payeur est un **autre client connu** (AC-2), `review` vaut
   `confirm` / `rent_other_customer`.
2. **AC-2 — Autre client connu.** Le nom du payeur a une note positive avec un client de la société (O1), et aucun
   cotitulaire du bail proposé n'a la note `1.0` (O2). Un nom vide ne correspond à personne.
3. **AC-3 — Priorité** : `several_customers`, `rent_uncertain`, `doubtful_name`, **`rent_other_customer`**,
   `old_rent_unknown_payer`. La raison neuve passe avant celle du vieux loyer, qui dirait à tort « le payeur n'est pas reconnu ».
4. **AC-4 — Rien d'autre ne change** : ni les candidates, ni leur ordre, ni les notes, ni la règle d'affectation, ni
   l'acceptation, qui n'exige toujours aucune preuve du geste.
5. **AC-5 — Lecture bornée.** Les noms des clients et des cotitulaires se lisent une fois par page, et seulement si un loyer
   figure parmi les factures lues. Les deux lectures sont scopées à la société.
6. **AC-6 — L'écran** montre la phrase propre à cette raison (§ « Textes »), avec le nom écrit par la banque et le client du
   loyer, puis la case *C'est bien ce client*. *Accepter* reste grisé jusqu'à la réponse ; *Choisir une autre facture* reste
   offert s'il y a plusieurs factures client. Mécanisme de la 116-6, sans changement.

### Déroulés

| Cas (loyer de Duval, 1500 francs, dû depuis dix jours) | Résultat |
|---|---|
| Rossi, client, paie 1500 ; son propre loyer n'est pas validé | confirmation |
| Le conjoint de Duval, client de la société | confirmation |
| Le conjoint, inscrit au carnet mais **non coché** *Client*, ou absent du carnet | aucun geste (question Q1) |
| Un cotitulaire du bail, client ou non | aucun geste |
| Un cotitulaire au nom douteux, client | confirmation |
| Payeur inconnu | aucun geste ; loyer échu depuis plus de 30 jours : `old_rent_unknown_payer`, inchangé |
| Rossi, et le loyer est échu depuis plus de 30 jours | confirmation, raison neuve |
| Rossi écrit la référence QR ou le numéro complet du loyer de Duval | aucun geste |
| Rossi a une facture ordinaire à lui, de 1500 aussi | la sienne d'abord, aucun geste (inchangé) |
| Rossi a une facture à lui à quelques centimes au-dessus, ou un loyer plus élevé | choix, `rent_uncertain` (inchangé) |
| Rossi a d'autres factures ouvertes, de montants éloignés, donc non candidates | confirmation |
| Rossi, et Duval doit trois mois égaux du même bail | le plus ancien, confirmation |

## Sites

| Fichier | Changement |
|---|---|
| `crates/kesh-db/src/repositories/reconciliation.rs`, près de `find_open_rents_by_contact` (`:1122`) | deux lectures : noms des contacts `is_client` de la société, archivés compris ; noms des cotitulaires par bail (`lease_parties` jointe à `leases` pour la société, rôle `tenant`), par tranches de `MAX_IN_CLAUSE_IDS`. En-tête du module à compléter |
| `crates/kesh-reconciliation/src/matching.rs:579` | `payer_name_score` rendue publique ; rien d'autre. `PaymentTexts` l'est déjà |
| `crates/kesh-api/src/routes/reconciliation.rs:538-549` | variante `RentOtherCustomer` de `ReviewReason` |
| idem, `:343-347` | champ `#[serde(skip)] paid_by_other_customer: bool` de `ReconciliationCandidate`, sur le modèle de `past_payment_window`. Constructeurs : `:2251`, `:2377`, `:2431`, `:9428`, `:9468`, `:9973`, et `reconciliation_vat.rs:266` |
| idem, `:2059-2087` (Pass 3) | les deux lectures, si `lease_ids` n'est pas vide |
| idem, après `order_candidates` (Pass 4, `:2473`), avant `row_review` (`:2485`) | poser le champ sur la **première** candidate seulement, si c'est un loyer sans référence ni nom |
| idem, `:561-607` | `row_review` : la branche neuve avant `old_rent_unknown_payer` ; doc-comment |
| `frontend/src/lib/features/reconciliation/reconciliation.types.ts:237-244` | la raison de plus |
| `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte:811` | la phrase |
| `crates/kesh-i18n/locales/*/messages.ftl` | une clé, à la suite de `reconciliation-review-old-rent` |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal`, recompté par la garde |
| `docs/api-external.md:2208-2213`, `:3285` | la raison, l'ordre des raisons ; la phrase sur les personnes du bail, que le rapprochement lit désormais pour les seuls cotitulaires |

**Modules touchés** : cinq (`kesh-db`, `kesh-reconciliation` pour une visibilité, `kesh-api`, `kesh-i18n`,
`frontend/…/reconciliation`). La borne du splitting n'est pas dépassée.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-rent-other-customer` | Le nom du payeur correspond à un autre client que le locataire. Banque : { $bank }. Client : { $contact }. | Der Name des Zahlers entspricht einem anderen Kunden als dem Mieter. Bank: { $bank }. Kunde: { $contact }. | Il nome di chi ha pagato corrisponde a un cliente diverso dall’inquilino. Banca: { $bank }. Cliente: { $contact }. | The payer’s name matches a customer other than the tenant. Bank: { $bank }. Customer: { $contact }. |

## Tests et mutations

- **`kesh-api`**, unitaires de `row_review` (module `row_review_tests`, `:9947`) :
  `loyer_paye_par_un_autre_client_confirmation` (JSON compris ; fragment de numéro ; deux mois du même bail),
  `autre_client_et_numero_complet_rien`, `autre_client_et_vieux_loyer_raison_neuve`,
  `autre_client_et_loyer_dispute_choix`, `autre_client_facture_ordinaire_rien` (champ posé sur une facture sans bail).
- **`kesh-api`**, `tests/reconciliation_e2e.rs`, sur la base (`client_1166`, `loyer_1162b`) :
  `loyer_paye_par_un_client_connu_se_confirme` (Rossi sans loyer validé ; puis archivé ; puis non coché *Client* : `null` ;
  puis client homonyme d'une **autre société** : `null`), `cotitulaire_du_bail_n_est_pas_un_tiers` (rôle `tenant` : `null` ;
  `spouse`, `guarantor`, `occupant` : confirmation ; cotitulaire d'un **autre** bail : confirmation),
  `client_connu_qui_cite_la_reference_rien`, `client_connu_avec_sa_propre_facture_exacte_rien`,
  `accepter_sans_confirmation_reste_admis` (appel direct : 200, loyer soldé, mêmes lignes d'écriture qu'aujourd'hui).
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `noms_des_clients_de_la_societe`, `cotitulaires_par_bail`.
- **Vitest**, `ReconciliationProposals.test.ts` : la phrase exacte, *Accepter* grisé puis libéré par la case.
- **Playwright**, `reconciliation-rent-choice.spec.ts` : un client connu paie le loyer d'un autre ; confirmé, puis accepté.

| Mutation | Test qui rougit |
|---|---|
| M1 : branche neuve retirée | `loyer_paye_par_un_autre_client_confirmation` |
| M2 : branche neuve placée après le vieux loyer | `autre_client_et_vieux_loyer_raison_neuve` |
| M3 : condition « loyer » retirée | `autre_client_facture_ordinaire_rien` |
| M4 : cotitulaires ignorés | `cotitulaire_du_bail_n_est_pas_un_tiers` |
| M5 : filtre du rôle retiré | idem, `spouse` |
| M6 : cotitulaires de tous les baux confondus | idem, autre bail |
| M7 : filtre de la société retiré à la lecture des clients | `loyer_paye_par_un_client_connu_se_confirme` |
| M8 : contacts archivés écartés | idem, Rossi archivé |
| M9 : filtre `is_client` retiré | idem, non coché *Client* |
| M10 : phrase du nom douteux gardée à l'écran | Vitest, phrase exacte |

## Manuel (`.tex` seulement, les PDF à la release)

`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` :

- § *Un loyer, et plusieurs factures possibles* (après `R3329`, `:144`) — la règle, écrite **une fois** : un loyer au montant exact que paie un
  autre de vos clients se confirme, conjoint compris ; un client archivé compte aussi ; un cotitulaire noté sur la fiche du bail ne
  demande rien ; une personne qui n'est pas inscrite comme client est, pour Kesh, un payeur inconnu.
- § *Une ligne qui attend votre réponse* (`:189`, `:192`) — renvoi à cette règle.
- `R2073` (`:202`) — la confirmation revient à chaque paiement : pour un tiers, compléter la fiche du client n'y change rien. Demandez-lui
  le numéro de la facture dans la communication ou, s'il est cotitulaire, notez-le sur la fiche du bail.

Ailleurs : `factures-recurrentes.tex`, `R2191` (`:311`), qui dit que Kesh ne compare le payeur qu'au destinataire ;
`mise-a-jour-de-kesh.tex:511`, la liste des cas à confirmer. Marqueurs `R` neufs à la suite du dernier employé.

## Notes de version

- Un loyer au montant exact payé par un autre client que le locataire, conjoint compris, se confirme avant d'être accepté. Un
  cotitulaire noté sur la fiche du bail ne demande rien.
- API : une raison de plus dans `review`, `rent_other_customer`.

## Recette visuelle

Données inventées, thème clair, hors du dépôt : la ligne à confirmer avant et après la case ; *Accepter* grisé et sa phrase ; la
même ligne avec deux mois du même bail, donc *Choisir une autre facture* ; un cotitulaire, sans geste.

## Tâches

- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — Lectures, champ, `row_review`, guide de l'API ; commit.
- [ ] **T3** — Écran, quatre langues, gardes d'inventaire ; commit.
- [ ] **T4** — Manuel ; commit.
- [ ] **T5** — Mutations, recette visuelle, gate complet (`kesh-db` touché), E2E complet, Dev Agent Record.

## Dev Notes

- **Angles morts assumés** :
  - l'IBAN du payeur n'est pas lu ; un nom que la banque écrit trop différemment reste inconnu ;
  - un client au nom court (« Martin ») est reconnu dans « Martin Dupont », inconnu : une confirmation de trop, jamais une de moins ;
  - un client homonyme d'un cotitulaire passe pour le cotitulaire ;
  - un cotitulaire qui paie un loyer échu depuis plus de 30 jours reçoit encore `old_rent_unknown_payer`, comme aujourd'hui ;
  - la confirmation n'est pas mémorisée : elle revient chaque mois (« un appariement automatique propose, il ne crée jamais ») ;
  - un client de l'API peut ignorer `review` ;
  - une facture ordinaire ou un décompte de charges payés par un autre client ne se confirment pas (O3).
- **Montant** : la règle ne relit pas `amount_score`. Sans nom ni référence complète, un loyer n'est candidat qu'au montant exact,
  ou par un fragment de numéro à cinq centimes près ; ce second cas se confirme aussi, comme pour `old_rent_unknown_payer`.
- **P8** : le commentaire de `20261227000002_lease_parties.sql` dit qu'aucun rapprochement ne lit cette table. Il ne se modifie pas ;
  la présente fiche fait foi.
- **Fiche 116-2b** : son paragraphe « En attente de décision » est tranché ici. L'annoter d'un renvoi daté au moment du développement.

## Questions au Project Lead

- **Q1** — Un conjoint, un garant ou un occupant noté sur la fiche du bail mais **non coché** *Client* reste un payeur inconnu : aucun
  geste. Faut-il le confirmer aussi ? Proposition : non, la décision parle d'un client connu. L'étendre coûte une condition de
  lecture et une phrase d'écran moins précise.

## Change Log

- 2026-12-29 — Fiche rédigée ; validation à faire.
