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
  demande une. La décision porte sur l'**identité** du payeur. Elle couvre donc le loyer échu depuis plus de 30 jours
  (`old_rent_unknown_payer`, 116-2b), que Kesh ne fait confirmer que si le payeur n'est pas reconnu : quand une personne du bail
  paie, cette raison n'est plus vraie. Elle vaut alors le locataire reconnu, qui ne confirme rien. **Reconnue** veut dire avec
  certitude (note `1.0`), comme pour lui : un nom seulement douteux garde les confirmations d'aujourd'hui.
- **D3** (précision de l'orchestrateur, 2026-12-29) — Entre plusieurs loyers à égalité, la demande de **choisir** (`choose`) reste,
  même si une personne du bail paie : ce n'est pas une confirmation.

**Choix de rédaction, que Guy peut défaire** :

- **O1** — « Connu » : le nom du payeur correspond, ferme **ou** douteux (règle de la 116-6), à un contact de la société coché
  *Client*, **actif ou archivé**. Un ancien locataire archivé dont l'ordre permanent court encore est le cas le plus utile.
- **O2** — « Notée dans le bail » : un contact de la section *Personnes du bail* (`lease_parties.contact_id`), **quel que soit
  son rôle**, coché *Client* ou non, archivé ou non. S'il est aussi client, **le bail l'emporte**.
- **O3** — La règle vaut pour les loyers établis depuis un bail (`lease_kind = 'rent'`), non pour un décompte de charges ni une
  facture ordinaire.
- **O4** — D2 lève aussi le nom **douteux** du locataire (`doubtful_name`) si une personne du bail est reconnue avec certitude :
  c'est la même question d'identité.
- **O5** — Un client absent du bail dont le nom est **exactement** celui du payeur l'emporte sur un locataire ou une personne du
  bail reconnus par la seule contenance : « Muller » est au bail, « Muller Sàrl », cliente, paie. « Exactement » : les mêmes
  mots, selon `name_words` (ordre, accents et casse ignorés).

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
  (`LEASE_PARTY_IS_TENANT`) : son nom est celui du client de la facture.
- **La note `1.0` couvre la contenance en mots entiers** (`matching.rs:584-588`) : « Muller » est reconnu dans « Muller Sàrl ».
  Le nom exact d'un autre client n'est alors pas vu, sauf s'il a une facture candidate (`several_customers`).
- **Loyer échu depuis plus de 30 jours** : `old_rent_unknown_payer` se pose si ni référence, ni numéro, ni nom du **locataire** ne
  désigne le loyer (`:601`). Le locataire reconnu ne la reçoit pas ; une personne du bail, si. D2 la lève pour elle.
- **Référence QR ou numéro complet** (`reference_score == 1.0`) : `designated`, aucune confirmation. Inchangé.
- **Le serveur ne refuse pas une ligne non confirmée**, quelle que soit la raison : `POST /reconciliation/accept` exécute la
  facture nommée (116-6, AC-9 ; doc-comment `:575-576`). Seul l'écran retient le lot (`awaitingGesture`, `row-review.ts`). Le
  guide de l'API le dit (`docs/api-external.md:2206`). Aucun outil MCP ne touche au rapprochement (`crates/kesh-api/src/mcp`).
- **Écran** : `reviewReasonText` (`ReconciliationProposals.svelte:798-829`) rend la phrase du **nom douteux** pour toute raison
  de confirmation qu'il ne connaît pas.

## Critères d'acceptation

1. **AC-1 — Qui paie.** Jugé pour la première candidate seulement, si elle est un loyer **au montant exact** (`amount_score` de
   `1.0`) que ni la référence QR ni le numéro complet ne désigne. « Au bail » réunit le locataire et les personnes du bail
   proposé ; « client absent », tout client de la société hors de ces personnes, écartées par leur `contact_id`. Le **premier**
   cas qui vaut l'emporte :

   | # | Le nom du payeur | Verdict |
   |---|---|---|
   | 1 | est exactement celui de quelqu'un au bail | au bail |
   | 2 | est exactement celui d'un client absent | autre client |
   | 3 | a la note `1.0` avec quelqu'un au bail | au bail |
   | 4 | a la note `0.5` avec le locataire | inconnu |
   | 5 | a une note positive avec un client absent | autre client |
   | 6 | tout le reste, nom vide compris | inconnu |

   Aux cas 2 et 5, le client retenu est celui de la meilleure note, puis du plus petit identifiant.
2. **AC-2 — Le geste.** Au bail : aucune confirmation à cause du payeur, ni `doubtful_name`, ni `rent_other_customer`, ni
   `old_rent_unknown_payer`. Autre client : `confirm` / `rent_other_customer`. Inconnu : comme aujourd'hui.
3. **AC-3 — Priorité** : `several_customers`, `rent_uncertain`, référence ou numéro complet (rien), puis le verdict de l'AC-1 :
   autre client ou au bail ; à défaut, `doubtful_name` et `old_rent_unknown_payer`, inchangés.
4. **AC-4 — Rien d'autre ne change** : ni les candidates, ni leur ordre, ni les notes, ni la règle d'affectation, ni
   l'acceptation, qui n'exige toujours aucune preuve du geste.
5. **AC-5 — Lecture bornée.** Les noms des clients et des personnes du bail se lisent une fois par page, et seulement si un loyer
   figure parmi les factures lues. Les deux lectures sont scopées à la société. Chaque nom de contact se prépare (forme
   normalisée, mots) **une fois par page**, non une fois par transaction ; les clients absents ne se comparent que si le cas 1 ne
   vaut pas.
6. **AC-6 — L'écran** nomme le payeur écrit par la banque, le client reconnu et le locataire du loyer (§ « Textes »). La case de
   cette raison dit « Ce paiement règle bien ce loyer » ; les autres raisons gardent *C'est bien ce client*. *Accepter* reste
   grisé jusqu'à la réponse ; *Choisir une autre facture* reste offert s'il y a plusieurs factures client. Mécanisme de la
   116-6, sans changement.
7. **AC-7 — API** : chaque proposition porte `payerCustomerName`, le nom du client reconnu quand `review` vaut
   `rent_other_customer`, `null` sinon. Champ additif.

### Déroulés

| Cas (loyer de Duval, 1500 francs, dû depuis dix jours) | Résultat |
|---|---|
| Rossi, client, paie 1500 ; son propre loyer n'est pas validé | confirmation |
| Conjoint, garant, occupant ou cotitulaire noté dans le bail et reconnu, client ou non | aucun geste |
| Le même, et le loyer est échu depuis plus de 30 jours | aucun geste (une confirmation aujourd'hui) |
| Le même, au nom seulement **douteux** | comme aujourd'hui : aucun geste, ou `old_rent_unknown_payer` au-delà de 30 jours |
| « Muller » est locataire ; « Muller Sàrl », cliente absente du bail, paie | confirmation |
| « Muller » est locataire ; « Muller Sàrl », que Kesh ne connaît pas, paie | aucun geste (inchangé) |
| Un client a exactement le nom du locataire | aucun geste : cas rare, écrit au manuel |
| Le locataire est « Anna Rossi », sa conjointe notée au bail « Joanna Rossi » paie | aucun geste (nom douteux aujourd'hui) |
| « Anna Rossi » est notée au bail, « Joanna Rossi », cliente absente du bail, paie | confirmation |
| Un loyer payé **en moins**, quel que soit le payeur | inchangé : D1 et D2 parlent du montant exact |
| Un conjoint client, mais **non noté** dans le bail | confirmation |
| Un conjoint ni client, ni noté dans le bail | aucun geste, payeur inconnu |
| Une personne notée dans un **autre** bail, cliente | confirmation |
| Une personne du bail, et deux loyers égaux de baux différents que rien ne départage | choix, `rent_uncertain` (inchangé) |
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
| `crates/kesh-reconciliation/src/matching.rs`, près de `payer_name_score` (`:579`) | le verdict de l'AC-1, fonction pure sur le paiement, le locataire, les personnes du bail et les clients aux noms préparés ; elle réemploie `payer_name_score` et `name_words`, dont les notes ne changent pas |
| `crates/kesh-api/src/routes/reconciliation.rs:538-549` | variante `RentOtherCustomer` de `ReviewReason` |
| idem, `:343-347` | champ `#[serde(skip)] rent_payer: RentPayer` (`Unknown`, `OnLease`, `OtherCustomer` avec le nom du client) de `ReconciliationCandidate`, sur le modèle de `past_payment_window`. Constructeurs : `:2251`, `:2377`, `:2431`, `:9428`, `:9468`, `:9973`, et `reconciliation_vat.rs:266` |
| idem, `:127` | champ `payer_customer_name` de `ReconciliationProposal` |
| idem, `:2059-2087` (Pass 3) | les deux lectures et la préparation des noms, si `lease_ids` n'est pas vide |
| idem, après `order_candidates` (Pass 4, `:2473`), avant `row_review` (`:2485`) | poser le champ sur la **première** candidate seulement, si c'est un loyer au montant exact sans référence complète |
| idem, `:561-607` | `row_review` : le verdict se lit après `rent_is_disputed` et `designated`, avant `named` ; doc-comment |
| `frontend/src/lib/features/reconciliation/reconciliation.types.ts:237-244` | la raison et `payerCustomerName`, facultatif |
| `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte:816`, `:1645-1659` | la phrase, le libellé de la case |
| `crates/kesh-i18n/locales/*/messages.ftl` | deux clés, à la suite de `reconciliation-review-old-rent` |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal`, recompté par la garde |
| `docs/api-external.md:2206-2213`, `:3285` | la raison neuve, l'ordre des raisons, `payerCustomerName` ; les **définitions** de `doubtful_name` et de `old_rent_unknown_payer`, que lève une personne du bail reconnue (`contactScore` de `0.5` avec `review` à `null`) ; la phrase sur les personnes du bail, que le rapprochement lit désormais |

**Modules touchés** : cinq (`kesh-db`, `kesh-reconciliation`, `kesh-api`, `kesh-i18n`,
`frontend/…/reconciliation`). La borne du splitting n'est pas dépassée.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-rent-other-customer` | Le payeur « { $bank } » correspond à votre client { $payer }, qui ne figure pas dans le bail. Ce loyer est dû par { $tenant }. | Der Zahler «{ $bank }» entspricht Ihrem Kunden { $payer }, der nicht im Mietvertrag steht. Diesen Mietzins schuldet { $tenant }. | Chi ha pagato, «{ $bank }», corrisponde al vostro cliente { $payer }, che non figura nel contratto di locazione. Questa pigione è dovuta da { $tenant }. | The payer “{ $bank }” matches your customer { $payer }, who is not on the lease. This rent is owed by { $tenant }. |
| `reconciliation-review-confirm-rent` | Ce paiement règle bien ce loyer | Diese Zahlung begleicht diesen Mietzins | Questo pagamento salda proprio questa pigione | This payment does settle this rent |

## Tests et mutations

- **`kesh-reconciliation`**, unitaires du verdict, un par cas de l'AC-1 : `nom_exact_au_bail`,
  `client_absent_au_nom_exact_l_emporte_sur_la_contenance` (locataire, puis personne du bail), `personne_du_bail_reconnue`,
  `locataire_douteux_inconnu`, `client_absent_au_nom_douteux`, `personne_du_bail_douteuse_ne_dispense_pas`,
  `personne_du_bail_douteuse_et_cliente_n_est_pas_un_tiers`, `client_exact_retenu_avant_un_client_douteux`, `nom_vide_inconnu` ;
  `noms_des_contacts_prepares_une_fois` : le nombre de découpes ne croît pas avec les transactions (compteur
  `NAME_WORDS_CALLS`).
- **`kesh-api`**, unitaires de `row_review` (module `row_review_tests`, `:9947`) :
  `loyer_paye_par_un_autre_client_confirmation` (JSON compris ; locataire à `1.0` ; deux mois du même bail),
  `autre_client_et_numero_complet_rien`, `autre_client_et_vieux_loyer_raison_neuve`,
  `autre_client_et_loyer_dispute_choix`, `personne_du_bail_pas_de_confirmation_du_payeur` (loyer récent ; vieux loyer ;
  locataire au nom douteux), `personne_du_bail_et_loyer_dispute_choix`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs`, sur la base (`client_1166`, `loyer_1162b`) :
  - `loyer_paye_par_un_client_connu_se_confirme` : Rossi sans loyer validé, `payerCustomerName` compris ; puis archivé ; puis non
    coché *Client* : `null` ; puis client d'une **autre société** : `null` ;
  - `personne_notee_au_bail_ne_se_confirme_pas` : les quatre rôles ; cochée *Client* et non cochée ; archivée ; loyer de plus de
    30 jours ;
  - `personne_notee_dans_un_autre_bail_se_confirme` : Rossi, client, est noté au bail de Weber. **La même page porte ce second
    loyer** (1700 francs, et un crédit de 1700 francs d'un payeur inconnu), sans quoi l'autre bail n'est pas lu et M6 ne rougit
    pas ;
  - `autre_client_facture_ordinaire_rien` : Rossi paie 1200 francs, montant exact d'une facture ordinaire de Duval. **La même
    page porte un loyer** de Duval (1500 francs, et un crédit de 1500 francs d'un payeur inconnu), sans quoi aucun nom n'est lu et
    M3 ne rougit pas ;
  - `loyer_a_trois_centimes_payeur_client_inchange` : fragment de numéro, payeur client absent du bail, puis noté au bail et
    client : `null` ;
  - `client_connu_qui_cite_la_reference_rien`, `client_connu_avec_sa_propre_facture_exacte_rien`,
    `accepter_sans_confirmation_reste_admis` (appel direct : 200, loyer soldé, mêmes lignes d'écriture qu'aujourd'hui).
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `noms_des_clients_de_la_societe`, `personnes_par_bail` (deux baux, autre
  société).
- **Vitest**, `ReconciliationProposals.test.ts` : la phrase exacte avec ses trois noms, le libellé de la case, celui des autres
  raisons inchangé, *Accepter* grisé puis libéré.
- **Playwright**, `reconciliation-rent-choice.spec.ts` : un client connu paie le loyer d'un autre ; confirmé, puis accepté.

| Mutation | Test qui rougit |
|---|---|
| M1 : branche « autre client » retirée de `row_review` | `loyer_paye_par_un_autre_client_confirmation` |
| M2 : elle est placée après le vieux loyer | `autre_client_et_vieux_loyer_raison_neuve` |
| M3 : condition « loyer » retirée | `autre_client_facture_ordinaire_rien` |
| M4 : personnes du bail ignorées | `personne_notee_au_bail_ne_se_confirme_pas` |
| M5 : lecture réduite au rôle `tenant` | idem, `spouse` |
| M6 : personnes de tous les baux confondues | `personne_notee_dans_un_autre_bail_se_confirme` |
| M7 : filtre de la société retiré à la lecture des clients | `loyer_paye_par_un_client_connu_se_confirme` |
| M8 : contacts archivés écartés | idem, Rossi archivé |
| M9 : filtre `is_client` retiré | idem, non coché *Client* |
| M10 : phrase ou case du nom douteux gardée à l'écran | Vitest |
| M11 : « au bail » jugé après le nom douteux | `personne_du_bail_pas_de_confirmation_du_payeur`, locataire douteux |
| M12 : « au bail » jugé après le vieux loyer | idem, vieux loyer |
| M13 : cas 2 retiré | `client_absent_au_nom_exact_l_emporte_sur_la_contenance` |
| M14 : une note de `0.5` au bail dispense | `personne_du_bail_douteuse_ne_dispense_pas` |
| M15 : montant exact non exigé | `loyer_a_trois_centimes_payeur_client_inchange` |
| M16 : personnes du bail non écartées des clients | `personne_du_bail_douteuse_et_cliente_n_est_pas_un_tiers` |
| M17 : cas 1 retiré | `nom_exact_au_bail`, avec un client homonyme |

## Manuel (`.tex` seulement, les PDF à la release)

`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` :

- § *Un loyer, et plusieurs factures possibles* (après `R3329`, `:144`) — la règle, écrite **une fois**, pour un loyer payé **au
  montant exact** :
  - un contact coché *Client*, archivé compris, qui **ne figure pas dans le bail**, se confirme : la ligne nomme le payeur et le
    locataire, et vous cochez *Ce paiement règle bien ce loyer* ;
  - une personne notée dans *Personnes du bail*, quel que soit son rôle et même cliente, ne demande pas de confirmation à cause du
    payeur, si son nom est **reconnu** (`sec:nom-du-payeur`) ; un nom douteux ne suffit pas ;
  - un client absent du bail dont le nom est exactement celui du payeur se confirme, même si le nom du locataire y est contenu :
    « Muller » et « Muller Sàrl » ;
  - deux clients qui ont exactement le même nom, l'un au bail, l'autre non : Kesh ne les distingue pas et ne demande rien ;
  - un payeur qui n'est ni client, ni noté dans le bail, est inconnu ;
  - entre des loyers égaux de baux différents, que ni numéro ni nom de locataire ne départage, Kesh fait choisir, même si une
    personne du bail paie.
- `R3329` (`:144`) — « rien ne dit qui paie » : une personne du bail, reconnue, le dit, comme le locataire.
- `R3331` (`:148`), l'exemple — le nouveau locataire dont aucune facture n'est validée n'est pas encore client pour Kesh, sauf si la
  case est cochée : il reste un payeur inconnu. Raison de plus de valider d'abord les loyers du mois.
- § *Une ligne qui attend votre réponse* — son introduction (`:191`) annonce deux causes : ajouter la troisième, avec un renvoi à la
  règle ; `R2068` (`:194`) porte l'exception de la personne du bail reconnue.
- `R2073` (`:204`) — la confirmation revient à chaque paiement. Si le payeur vit dans le logement ou répond du loyer, notez-le dans
  le bail ; sinon, demandez-lui le numéro de la facture dans la communication.

Ailleurs : `factures-recurrentes.tex`, § *Noter les personnes du bail*, `R2191` (`:312`), devenue fausse : Kesh compare aussi le
payeur à ces personnes, pour ne pas demander de confirmation à cause du payeur, mais ne leur attribue pas le loyer ;
`mise-a-jour-de-kesh.tex:511`, la liste des cas à confirmer. Marqueurs `R` neufs à la suite du dernier employé.

## Notes de version

- Un loyer au montant exact payé par un client qui ne figure pas dans le bail se confirme avant d'être accepté. Une personne notée
  dans le bail (cotitulaire, conjoint, garant, occupant), et dont le nom est reconnu, ne demande pas de confirmation à cause du payeur, même pour un
  loyer échu depuis plus de 30 jours.
- API : une raison de plus dans `review`, `rent_other_customer`, et le champ `payerCustomerName`.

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
  - un client absent au nom court (« Martin ») est reconnu dans « Martin Dupont », payeur inconnu : une confirmation de trop. En
    sens inverse, un payeur **que Kesh ne connaît pas** et dont le nom contient celui du locataire passe pour lui, comme aujourd'hui ;
  - un client qui a exactement le nom du locataire ou d'une personne du bail passe pour elle, sans confirmation ;
  - un garant qui loue un autre objet au même loyer, non encore validé, se voit proposer sans geste le loyer du bail qu'il garantit ;
  - une personne notée au bail de l'appartement, et cliente, qui paie la place de parc d'un **autre** bail du même locataire reçoit une
    confirmation ;
  - un loyer payé **en moins** par « Muller Sàrl » pour « Muller » suit la règle d'aujourd'hui (`sec:loyer-paye-en-moins`) ;
  - la confirmation n'est pas mémorisée : elle revient chaque mois (« un appariement automatique propose, il ne crée jamais ») ;
  - un client de l'API peut ignorer `review` ;
  - une facture ordinaire ou un décompte de charges payés par un autre client ne se confirment pas (O3).
- **Montant** : le verdict exige `amount_score` à `1.0`, soit le reste dû, ou le reste dû plus les frais. Un loyer candidat par un
  fragment de numéro à cinq centimes près, ou payé en moins, garde les règles d'aujourd'hui.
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
- 2026-12-29 — **Portée de D2 précisée** : l'identité du payeur seulement. Elle couvre le loyer échu depuis plus de 30 jours, dont la
  confirmation ne se pose que si le payeur n'est pas reconnu (relu au code) ; le choix entre loyers à égalité est écrit comme décidé (D3).
- 2026-12-29 — **Validation, passe 1** (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW, prémisses relues au code, aucune
  réfutée. V1 : dispense réservée au nom reconnu avec certitude. V2 : un client absent au nom exact l'emporte sur la contenance
  (O5), règle réécrite en six cas ordonnés. V3 : phrase aux trois noms, case propre, `payerCustomerName`. V4 : phrase du manuel sur le
  choix. V5 : second loyer dans la page des tests de M3 et M6. LOW : guide, manuel, noms préparés une fois par page, test et mutation
  de l'exclusion par `contact_id`, cas rares, `sprint-status.yaml` et fichier d'epic. Montant exact désormais exigé pour les deux
  verdicts. Passe 2 à faire.
