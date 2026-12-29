# Story 116-2c : un loyer payé par un client connu, absent du bail, se confirme

Status: draft

*Rédigée le 2026-12-29, reprise le même jour sur `integration/loyers-0320` à `b8dfb63a6`, code relu à cette tête : les
numéros de ligne sont les siens. Née de la question laissée « En attente de décision » par la fiche 116-2b (passe 1 de revue).*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : celle des loyers, **v0.34.0** (numéro provisoire ; le guide de
l'API et le manuel de la branche disent encore 0.33.0, à corriger à l'intégration).
Branche : `story/116-2c-loyer-paye-par-un-tiers`. **Aucune migration. Aucune règle comptable ne change.**
Dépend de : 116-2b, 116-3, 116-6 (toutes dans la branche d'intégration). Bloque : rien.

## Ce qui est décidé

- **D1** (Guy, 2026-12-29) — Quand un paiement au montant exact d'un loyer vient d'un client **connu** qui n'est pas le
  locataire, Kesh propose le loyer mais demande une confirmation. *Sa mention du conjoint est remplacée par D2.*
- **D2** (Guy, 2026-12-29, page de décision, point 4) — Une personne **notée dans le bail** (conjoint, garant, occupant,
  cotitulaire) ne demande **jamais** de confirmation **à cause du payeur**. Seul un autre client connu, **absent du bail**, en
  demande une. La décision porte sur l'**identité** du payeur : la confirmation d'un loyer échu depuis plus de 30 jours
  (`old_rent_unknown_payer`, 116-2b) reste telle quelle, aussi quand une personne du bail paie.
- **D3** (précision de l'orchestrateur, 2026-12-29) — Entre plusieurs loyers à égalité, la demande de **choisir** (`choose`) reste,
  même si une personne du bail paie : ce n'est pas une confirmation.

**Choix de rédaction, que Guy peut défaire** :

- **O1** — « Connu » : le nom du payeur correspond, ferme **ou** douteux (règle de la 116-6), à un contact de la société coché
  *Client*, **actif ou archivé**. Un ancien locataire archivé dont l'ordre permanent court encore est le cas le plus utile.
- **O2** — « Notée dans le bail » : un contact de la section *Personnes du bail* (`lease_parties.contact_id`), **quel que soit
  son rôle**, coché *Client* ou non, archivé ou non. S'il est aussi client, **le bail l'emporte**.
- **O3** — La règle vaut pour les loyers établis depuis un bail (`lease_kind = 'rent'`), non pour un décompte de charges ni une
  facture ordinaire.
- **O4** — D2 lève le nom **douteux** du locataire (`doubtful_name`) si une personne du bail est mieux reconnue que lui : c'est
  une question d'identité.

## Story

En tant que bailleur,
je veux confirmer un loyer que paie un client étranger au bail,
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
- **Les personnes du bail ne sont pas lues** par le rapprochement (116-3, AC-6). `lease_parties` ne porte que `lease_id`,
  `contact_id` et `role` : une personne se reconnaît donc par le **nom de son contact** (`contacts.name`), comparé au nom du
  payeur (`bank_transactions.counterparty_name`) par `payer_name_score`. Le locataire de la fiche n'y figure pas
  (`LEASE_PARTY_IS_TENANT`) ; il reste jugé comme aujourd'hui.
- **Loyer échu depuis plus de 30 jours** : `old_rent_unknown_payer` se pose si ni référence, ni numéro, ni nom du **locataire** ne
  désigne le loyer (`:601`). Une personne du bail la reçoit donc aujourd'hui. Inchangé.
- **Référence QR ou numéro complet** (`reference_score == 1.0`) : `designated`, aucune confirmation. Inchangé.
- **Le serveur ne refuse pas une ligne non confirmée**, quelle que soit la raison : `POST /reconciliation/accept` exécute la
  facture nommée (116-6, AC-9 ; doc-comment `:575-576`). Seul l'écran retient le lot (`awaitingGesture`, `row-review.ts`). Le
  guide de l'API le dit (`docs/api-external.md:2206`). Aucun outil MCP ne touche au rapprochement (`crates/kesh-api/src/mcp`).
- **Écran** : `reviewReasonText` (`ReconciliationProposals.svelte:798-829`) rend la phrase du **nom douteux** pour toute raison
  de confirmation qu'il ne connaît pas.

## Critères d'acceptation

1. **AC-1 — Qui paie.** Pour la première candidate, si elle est un loyer que ni la référence QR, ni le numéro complet, ni le nom
   ferme de son client ne désigne, Kesh compare trois notes de nom (`1.0`, `0.5` ou `0.0`) : celle du **locataire** ; la
   meilleure des **personnes du bail** proposé ; la meilleure des **autres clients**, locataire et personnes du bail exclus par
   leur `contact_id`.
   - **Personne du bail** : le montant est exact (`amount_score == 1.0`), et sa note dépasse celle du locataire et égale ou
     dépasse celle des autres clients.
   - **Autre client** : sinon, la note du locataire est nulle et celle des autres clients est positive.
   - **Inconnu** : dans les autres cas. Un nom vide ne correspond à personne.
2. **AC-2 — Le geste.** Personne du bail : ni `doubtful_name`, ni `rent_other_customer` ; si le loyer est échu depuis plus de
   30 jours, `old_rent_unknown_payer`, comme aujourd'hui. Autre client : `confirm` / `rent_other_customer`. Inconnu : comme
   aujourd'hui.
3. **AC-3 — Priorité** : `several_customers`, `rent_uncertain`, `doubtful_name` (sauf personne du bail),
   **`rent_other_customer`**, `old_rent_unknown_payer`. La raison neuve passe avant celle du vieux loyer, qui dirait à tort
   « le payeur n'est pas reconnu ».
4. **AC-4 — Rien d'autre ne change** : ni les candidates, ni leur ordre, ni les notes, ni la règle d'affectation, ni
   l'acceptation, qui n'exige toujours aucune preuve du geste.
5. **AC-5 — Lecture bornée.** Les noms des clients et des personnes du bail se lisent une fois par page, et seulement si un loyer
   figure parmi les factures lues. Les deux lectures sont scopées à la société.
6. **AC-6 — L'écran** montre la phrase propre à cette raison (§ « Textes »), avec le nom écrit par la banque et le client du
   loyer, puis la case *C'est bien ce client*. *Accepter* reste grisé jusqu'à la réponse ; *Choisir une autre facture* reste
   offert s'il y a plusieurs factures client. Mécanisme de la 116-6, sans changement.

### Déroulés

| Cas (loyer de Duval, 1500 francs, dû depuis dix jours) | Résultat |
|---|---|
| Rossi, client, paie 1500 ; son propre loyer n'est pas validé | confirmation |
| Conjoint, garant, occupant ou cotitulaire noté dans le bail, client ou non | aucun geste |
| Le même, au nom douteux, sans autre client mieux reconnu | aucun geste |
| Le même, et le loyer est échu depuis plus de 30 jours | confirmation `old_rent_unknown_payer`, inchangé |
| Le locataire est « Anna Rossi », sa conjointe notée au bail « Joanna Rossi » paie | aucun geste (nom douteux aujourd'hui) |
| « Anna Rossi » est notée au bail, « Joanna Rossi », cliente absente du bail, paie | confirmation |
| Le locataire au nom douteux, le loyer payé **en moins** par une personne du bail | `doubtful_name`, inchangé : D2 parle du montant exact |
| Un conjoint client, mais **non noté** dans le bail | confirmation |
| Un conjoint ni client, ni noté dans le bail | aucun geste, payeur inconnu |
| Une personne notée dans un **autre** bail, cliente | confirmation |
| Une personne du bail, et deux loyers égaux de baux différents | choix, `rent_uncertain` (inchangé) |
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
| `crates/kesh-db/src/repositories/reconciliation.rs`, près de `find_open_rents_by_contact` (`:1122`) | deux lectures : `id` et nom des contacts `is_client` de la société, archivés compris ; personnes par bail, `contact_id` et nom (`lease_parties` jointe à `contacts`, et à `leases` pour la société, sans filtre de rôle ni d'archivage), par tranches de `MAX_IN_CLAUSE_IDS`. En-tête du module à compléter |
| `crates/kesh-reconciliation/src/matching.rs:579` | `payer_name_score` rendue publique ; rien d'autre. `PaymentTexts` l'est déjà |
| `crates/kesh-api/src/routes/reconciliation.rs:538-549` | variante `RentOtherCustomer` de `ReviewReason` |
| idem, `:343-347` | champ `#[serde(skip)] rent_payer: RentPayer` (`Unknown`, `OnLease`, `OtherCustomer`) de `ReconciliationCandidate`, sur le modèle de `past_payment_window`. Constructeurs : `:2251`, `:2377`, `:2431`, `:9428`, `:9468`, `:9973`, et `reconciliation_vat.rs:266` |
| idem, `:2059-2087` (Pass 3) | les deux lectures, si `lease_ids` n'est pas vide |
| idem, après `order_candidates` (Pass 4, `:2473`), avant `row_review` (`:2485`) | poser le champ sur la **première** candidate seulement, si c'est un loyer sans référence complète ni nom ferme ; la comparaison des trois notes est une fonction pure |
| idem, `:561-607` | `row_review` : `OnLease` écarte la branche du nom douteux, elle seule ; `OtherCustomer` avant `old_rent_unknown_payer` ; doc-comment |
| `frontend/src/lib/features/reconciliation/reconciliation.types.ts:237-244` | la raison de plus |
| `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte:816` | la phrase |
| `crates/kesh-i18n/locales/*/messages.ftl` | une clé, à la suite de `reconciliation-review-old-rent` |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal`, recompté par la garde |
| `docs/api-external.md:2208-2213`, `:3285` | la raison, l'ordre des raisons ; la phrase sur les personnes du bail, que le rapprochement lit désormais |

**Modules touchés** : cinq (`kesh-db`, `kesh-reconciliation` pour une visibilité, `kesh-api`, `kesh-i18n`,
`frontend/…/reconciliation`). La borne du splitting n'est pas dépassée.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-rent-other-customer` | Le nom du payeur correspond à un client qui ne figure pas dans le bail. Banque : { $bank }. Client : { $contact }. | Der Name des Zahlers entspricht einem Kunden, der nicht im Mietvertrag steht. Bank: { $bank }. Kunde: { $contact }. | Il nome di chi ha pagato corrisponde a un cliente che non figura nel contratto di locazione. Banca: { $bank }. Cliente: { $contact }. | The payer’s name matches a customer who is not on the lease. Bank: { $bank }. Customer: { $contact }. |

## Tests et mutations

- **`kesh-api`**, unitaires de `row_review` (module `row_review_tests`, `:9947`) :
  `loyer_paye_par_un_autre_client_confirmation` (JSON compris ; fragment de numéro ; deux mois du même bail),
  `autre_client_et_numero_complet_rien`, `autre_client_et_vieux_loyer_raison_neuve`,
  `autre_client_et_loyer_dispute_choix`, `personne_du_bail_pas_de_confirmation_du_payeur` (loyer récent ; locataire au nom
  douteux), `personne_du_bail_et_vieux_loyer_confirmation` (locataire au nom douteux compris), `personne_du_bail_et_loyer_dispute_choix`.
- **`kesh-api`**, unitaires de la comparaison des notes : `le_bail_l_emporte_a_egalite`,
  `autre_client_mieux_reconnu_que_la_personne_du_bail`, `locataire_douteux_sans_personne_du_bail`, `loyer_paye_en_moins_garde_le_nom_douteux`,
  `nom_vide_inconnu`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs`, sur la base (`client_1166`, `loyer_1162b`) :
  `loyer_paye_par_un_client_connu_se_confirme` (Rossi sans loyer validé ; puis archivé ; puis non coché *Client* : `null` ;
  puis client homonyme d'une **autre société** : `null`), `personne_notee_au_bail_ne_se_confirme_pas` (les quatre
  rôles ; cochée *Client* et non cochée ; archivée ; loyer de plus de 30 jours : `old_rent_unknown_payer` ; notée dans un **autre** bail et cliente :
  confirmation), `autre_client_facture_ordinaire_rien`,
  `client_connu_qui_cite_la_reference_rien`, `client_connu_avec_sa_propre_facture_exacte_rien`,
  `accepter_sans_confirmation_reste_admis` (appel direct : 200, loyer soldé, mêmes lignes d'écriture qu'aujourd'hui).
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `noms_des_clients_de_la_societe`, `personnes_par_bail` (deux baux, autre société).
- **Vitest**, `ReconciliationProposals.test.ts` : la phrase exacte, *Accepter* grisé puis libéré par la case.
- **Playwright**, `reconciliation-rent-choice.spec.ts` : un client connu paie le loyer d'un autre ; confirmé, puis accepté.

| Mutation | Test qui rougit |
|---|---|
| M1 : branche neuve retirée | `loyer_paye_par_un_autre_client_confirmation` |
| M2 : branche neuve placée après le vieux loyer | `autre_client_et_vieux_loyer_raison_neuve` |
| M3 : condition « loyer » retirée | `autre_client_facture_ordinaire_rien` |
| M4 : personnes du bail ignorées | `personne_notee_au_bail_ne_se_confirme_pas` |
| M5 : lecture réduite au rôle `tenant` | idem, `spouse` |
| M6 : personnes de tous les baux confondues | idem, autre bail |
| M11 : nom douteux gardé malgré `OnLease` | `personne_du_bail_pas_de_confirmation_du_payeur`, locataire douteux |
| M12 : `OnLease` lève aussi le vieux loyer | `personne_du_bail_et_vieux_loyer_confirmation` |
| M13 : à égalité, l'autre client l'emporte | `le_bail_l_emporte_a_egalite` |
| M14 : toute note positive au bail dispense | `autre_client_mieux_reconnu_que_la_personne_du_bail` |
| M15 : montant exact non exigé pour la dispense | `loyer_paye_en_moins_garde_le_nom_douteux` |
| M7 : filtre de la société retiré à la lecture des clients | `loyer_paye_par_un_client_connu_se_confirme` |
| M8 : contacts archivés écartés | idem, Rossi archivé |
| M9 : filtre `is_client` retiré | idem, non coché *Client* |
| M10 : phrase du nom douteux gardée à l'écran | Vitest, phrase exacte |

## Manuel (`.tex` seulement, les PDF à la release)

`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` :

- § *Un loyer, et plusieurs factures possibles* (après `R3329`, `:144`) — la règle, écrite **une fois** : un loyer au montant exact
  que paie un de vos clients **absent du bail** se confirme, client archivé compris ; une personne notée dans *Personnes du bail*,
  quel que soit son rôle, ne demande jamais de confirmation à cause du payeur, même si elle est aussi cliente, mais un loyer échu
  depuis plus de 30 jours se confirme encore ; Kesh la
  reconnaît au nom de son contact, qu'il faut donc écrire comme la banque ; quelqu'un qui n'est ni client, ni noté dans le bail,
  est un payeur inconnu ; entre des loyers de baux différents, Kesh fait toujours choisir.
- `R3329` (`:144`) — préciser que la confirmation du vieux loyer vaut aussi quand une personne du bail paie.
- § *Une ligne qui attend votre réponse* (`:191`, `:194`) — renvoi à cette règle.
- `R2073` (`:204`) — la confirmation revient à chaque paiement. Si le payeur vit dans le logement ou répond du loyer, notez-le dans
  le bail ; sinon, demandez-lui le numéro de la facture dans la communication.

Ailleurs : `factures-recurrentes.tex`, § *Noter les personnes du bail*, `R2191` (`:312`), devenue fausse : Kesh compare aussi le
payeur à ces personnes, pour ne pas demander de confirmation à cause du payeur, mais ne leur attribue pas le loyer ; `mise-a-jour-de-kesh.tex:511`,
la liste des cas à confirmer. Marqueurs `R` neufs à la suite du dernier employé.

## Notes de version

- Un loyer au montant exact payé par un client qui ne figure pas dans le bail se confirme avant d'être accepté. Une personne notée
  dans le bail (cotitulaire, conjoint, garant, occupant) ne demande pas de confirmation à cause du payeur ; un loyer échu depuis
  plus de 30 jours se confirme toujours comme avant.
- API : une raison de plus dans `review`, `rent_other_customer`.

## Recette visuelle

Données inventées, thème clair, hors du dépôt : la ligne à confirmer avant et après la case ; *Accepter* grisé et sa phrase ; la
même ligne avec deux mois du même bail, donc *Choisir une autre facture* ; un conjoint noté au bail, sans geste.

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
  - un client homonyme d'une personne du bail passe pour elle, sans confirmation ;
  - une personne du bail qui paie un loyer échu depuis plus de 30 jours lit « le payeur n'est pas reconnu », phrase inchangée ;
  - la confirmation n'est pas mémorisée : elle revient chaque mois (« un appariement automatique propose, il ne crée jamais ») ;
  - un client de l'API peut ignorer `review` ;
  - une facture ordinaire ou un décompte de charges payés par un autre client ne se confirment pas (O3).
- **Montant** : `rent_other_customer` ne relit pas `amount_score` ; seule la dispense d'une personne du bail l'exige. Sans nom ni référence complète, un loyer n'est candidat qu'au montant exact,
  ou par un fragment de numéro à cinq centimes près ; ce second cas se confirme aussi, comme pour `old_rent_unknown_payer`.
- **P8** : le commentaire de `20261227000002_lease_parties.sql` dit qu'aucun rapprochement ne lit cette table. Il ne se modifie pas ;
  la présente fiche fait foi.
- **Fiche 116-2b** : son paragraphe « En attente de décision » est tranché ici. L'annoter d'un renvoi daté au moment du développement.

## Questions au Project Lead

Aucune. La question du conjoint, du garant et de l'occupant est tranchée par D2.

## Change Log

- 2026-12-29 — Fiche rédigée ; validation à faire.
- 2026-12-29 — **Décision de Guy (D2)** : une personne notée dans le bail ne demande jamais de confirmation à cause du payeur. O2 réécrit, O4 neuf,
  AC-1 à AC-3, déroulés, sites, textes, tests, mutations et manuel repris ; Q1 retirée. Branche reposée sur `b8dfb63a6`, release
  visée v0.34.0. Validation à faire.
- 2026-12-29 — **Portée de D2 précisée** : l'identité du payeur seulement. La confirmation du loyer échu depuis plus de 30 jours
  reste ; le choix entre loyers à égalité est écrit comme décidé (D3).
