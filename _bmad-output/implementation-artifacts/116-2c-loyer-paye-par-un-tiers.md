# Story 116-2c : un loyer payé par un client connu, absent du bail, se confirme

Status: done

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
  paie, cette raison n'est plus vraie. Elle vaut alors le locataire reconnu, qui ne confirme rien.
- **D3** (précision de l'orchestrateur, 2026-12-29) — Entre plusieurs loyers à égalité, la demande de **choisir** (`choose`) reste,
  même si une personne du bail paie : ce n'est pas une confirmation.
- **D4** (Guy, 2026-12-29) — Quand le nom du payeur convient à la fois au bail et à un client absent du bail, Kesh compare finement,
  « afin d'éviter toute erreur ». Principe général : « je préfère les propositions que l'utilisateur confirme plutôt qu'un
  automatisme ». **Dans le doute, Kesh demande.**
- **D5** (Guy, 2026-12-29) — Un nom **douteux** garde la confirmation d'aujourd'hui, même pour un couple noté au bail dont la banque
  inverse les noms (« Muster Hans und Anna »). Remède au manuel : écrire la fiche comme la banque, ou donner le numéro de la facture.

**Choix de rédaction, que Guy peut défaire** (la règle complète est à l'AC-1, et nulle part ailleurs) :

- **O1** — « Connu » : le nom du payeur correspond, ferme **ou** douteux (règle de la 116-6), à un contact de la société coché
  *Client*, **actif ou archivé**. Un ancien locataire archivé dont l'ordre permanent court encore est le cas le plus utile.
- **O2** — « Notée dans le bail » : un contact de la section *Personnes du bail* (`lease_parties.contact_id`), **quel que soit
  son rôle**, coché *Client* ou non, archivé ou non. S'il est aussi client, il compte
  **au bail**, jamais parmi les clients absents.
- **O3** — La règle vaut pour les loyers établis depuis un bail (`lease_kind = 'rent'`), non pour un décompte de charges ni une
  facture ordinaire.
- **O4** — D2 lève aussi le nom **douteux** du locataire (`doubtful_name`) quand le verdict de l'AC-1 est « au bail » : c'est la même
  question d'identité.
- **O5** — « Reconnue », pour une personne du bail, veut dire avec certitude (note `1.0`), comme pour le locataire.
- **O6** — À égalité de mots communs, l'AC-1 a) départage. Exemple où Kesh demande : « Muller » seul désigne aussi bien
  « Muller Sàrl », au bail, que « Muller SA », absente (application de D4).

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
  Le nom plus précis d'un autre client n'est alors pas vu, sauf s'il a une facture candidate (`several_customers`).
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
   proposé ; « client absent », tout client de la société hors de ces personnes, écartées par leur `contact_id`.

   Les **mots communs** d'un nom avec le payeur se comptent sur `name_words`, répétitions comprises. Un nom y est **en entier** si
   tous ses mots sont parmi ceux du payeur (`includes_words`), et non si la chaîne y figure : ni l'ordre ni les accents ne comptent.

   - **a)** quelqu'un au bail a la note `1.0` ; soit *n* le plus grand nombre de mots communs des noms du bail à `1.0`. **Autre
     client** si un client absent à **note positive** en a plus de *n*, ou si un client absent à `1.0` en a *n* et qu'aucun nom du
     bail à *n* mots n'est en entier chez le payeur (O6) ; sinon **au bail** ;
   - **b)** à défaut, le locataire a la note `0.5` : **inconnu**, donc `doubtful_name`, comme aujourd'hui (D5) ;
   - **c)** à défaut, un client absent a une note positive : **autre client** ;
   - **d)** à défaut, nom vide compris : **inconnu**.

   Le client **nommé** est, parmi les absents à note positive, celui qui a le plus de mots communs, puis la meilleure note, puis le
   moins de mots en trop, puis le plus petit identifiant.
2. **AC-2 — Le geste.** Au bail : aucune confirmation à cause du payeur, ni `doubtful_name`, ni `rent_other_customer`, ni
   `old_rent_unknown_payer`. Autre client : `confirm` / `rent_other_customer`. Inconnu : comme aujourd'hui.
3. **AC-3 — Priorité** : `several_customers`, `rent_uncertain`, référence ou numéro complet (rien), puis le verdict de l'AC-1 :
   autre client ou au bail ; à défaut, `doubtful_name` et `old_rent_unknown_payer`, inchangés.
4. **AC-4 — Rien d'autre ne change** : ni les candidates, ni leur ordre, ni les notes, ni la règle d'affectation, ni
   l'acceptation, qui n'exige toujours aucune preuve du geste.
5. **AC-5 — Lecture bornée.** Les noms des clients et des personnes du bail se lisent une fois par page, et seulement si un loyer
   figure parmi les factures lues. Les deux lectures sont scopées à la société. Chaque nom lu **pour le verdict** se prépare
   (forme normalisée, mots) **une fois par page**, non une fois par transaction ; `propose_matches` garde ses propres découpes. Les mots
   communs ne se comptent que pour les noms à note positive.
6. **AC-6 — L'écran** nomme le payeur écrit par la banque, le client nommé (AC-1) et le locataire du loyer (§ « Textes »). La case de
   cette raison dit « Ce paiement règle bien ce loyer » ; les autres raisons gardent *C'est bien ce client*. *Accepter* reste
   grisé jusqu'à la réponse ; *Choisir une autre facture* reste offert s'il y a plusieurs factures client. Mécanisme de la
   116-6, sans changement.
7. **AC-7 — API** : chaque proposition porte `payerCustomerName`, le nom du client nommé (AC-1), quand `review` vaut
   `rent_other_customer`, `null` sinon. Champ additif.

### Déroulés

| Cas (loyer de Duval, 1500 francs, dû depuis dix jours) | Résultat |
|---|---|
| Rossi, client, paie 1500 ; son propre loyer n'est pas validé | confirmation |
| Conjoint, garant, occupant ou cotitulaire noté dans le bail, client ou non ; verdict « au bail » | aucun geste |
| Le même, et le loyer est échu depuis plus de 30 jours | aucun geste (avant cette story, une confirmation) |
| Le même, au nom seulement **douteux** | pas de dispense (AC-1, b à d) |
| « Muller » est locataire ; « Muller Sàrl », que Kesh ne connaît pas, paie | aucun geste (inchangé) |
| Un client absent a exactement le nom du locataire, que la banque écrit en entier | aucun geste : cas rare, écrit au manuel |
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

**Table des noms** (loyer récent, au montant exact ; c'est la table du test `nom_le_plus_precis`) :

| Payeur | Au bail (locataire d'abord) | Client absent | Résultat |
|---|---|---|---|
| Muller | Muller | Muller Sàrl | rien |
| Muller, 1003 Lausanne | Muller | Muller Sàrl | rien |
| Muller Sàrl | Muller | Muller Sàrl | confirmation |
| Muller Sàrl, 1003 Lausanne | Muller | Muller Sàrl | confirmation |
| Muller | Muller Sàrl | Muller | confirmation |
| Muller, 1003 Lausanne | Muller Sàrl | Muller | confirmation |
| Muller Sàrl | Muller Sàrl | Muller | rien |
| Muller Sàrl, 1003 Lausanne | Muller Sàrl | Muller | rien |
| Muller | Muller Sàrl | Muller SA | confirmation (O6) |
| Muller | Muller Sàrl | Muller Sàrl Lausanne | confirmation (O6) |
| Anna Muster | Hans und Anna Muster | Anna Muster | confirmation |
| Muster Hans und Anna | Hans und Anna Muster | Anna Muster | rien |
| Muster Hans und Anna | Hans Muster ; Anna Muster | — | `doubtful_name` (D5) |
| Hans und Anna Muster | Hans Muster ; Anna Muster | — | rien |
| Hans Muster, Bahnhofstrasse 1, 8001 Zürich | Hans Muster | Anna Muster | rien |
| Hans Muster | Hans Muster | Hans Muster | rien (homonymes) |
| Joanna Rossi | Duval ; Anna Rossi | Joanna Rossi | confirmation |
| Joanna Rossi | Anna Rossi | Joanna Rossi | `doubtful_name` (b) |
| Muller SARL Lausanne | Muller | Muller Sàrl | confirmation |
| Regie Dupont SA Geneve | Dupont | Régie Dupont SA | confirmation |
| Rossi Marco Lausanne | Rossi | Marco Rossi | confirmation |
| MUSTER HANS | Hans Muster | Hans Muster | rien (en entier, ordre inversé) |
| Hans Mueller | Hans Müller | Hans Müller | rien (en entier, accents) |
| Anna Muller | Hans und Anna Muller | Anna Maria Muller | rien (égalité, absente douteuse) |

## Sites

| Fichier | Changement |
|---|---|
| `crates/kesh-db/src/repositories/reconciliation.rs`, près de `find_open_rents_by_contact` (`:1122`) | deux lectures : `id` et nom des contacts `is_client` de la société, archivés compris ; personnes par bail, `contact_id` et nom (`lease_parties` jointe à `contacts`, et à `leases` pour la société, sans filtre de rôle ni d'archivage), par tranches de `MAX_IN_CLAUSE_IDS`. En-tête du module à compléter |
| `crates/kesh-reconciliation/src/matching.rs`, près de `payer_name_score` (`:579`) | un nom préparé (forme normalisée et mots) ; `payer_name_score` se scinde en un noyau sur ce nom et une enveloppe pour `propose_matches`, **mêmes notes et mêmes découpes qu'aujourd'hui** ; le verdict de l'AC-1, fonction pure |
| `crates/kesh-api/src/routes/reconciliation.rs:538-549` | variante `RentOtherCustomer` de `ReviewReason` |
| idem, `:343-347` | champ `#[serde(skip)] rent_payer: RentPayer` (`Unknown`, `OnLease`, `OtherCustomer` avec le nom du client) de `ReconciliationCandidate`, sur le modèle de `past_payment_window`. Constructeurs : `:2251`, `:2377`, `:2431`, `:9428`, `:9468`, `:9973`, et `reconciliation_vat.rs:266` |
| idem, `:127` | champ `payer_customer_name` de `ReconciliationProposal` |
| idem, `:2059-2087` (Pass 3) | les deux lectures et la préparation des noms, si `lease_ids` n'est pas vide |
| idem, après `order_candidates` (Pass 4, `:2473`), avant `row_review` (`:2485`) | poser le champ sur la **première** candidate seulement, si c'est un loyer au montant exact sans référence complète |
| idem, `:561-607` | `row_review` : le verdict se lit après `rent_is_disputed` et `designated`, avant `named` ; doc-comment |
| `frontend/src/lib/features/reconciliation/reconciliation.types.ts:230-244` | la raison, `payerCustomerName` facultatif, le doc-comment de `ProposalReview` |
| `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte:816`, `:1645-1659` | la phrase, le libellé de la case |
| `crates/kesh-i18n/locales/*/messages.ftl` | deux clés, à la suite de `reconciliation-review-old-rent` |
| `frontend/src/lib/shared/i18n-keys.test.ts` | `sitesTotal`, recompté par la garde |
| `docs/api-external.md:2206-2213`, `:3285` | la raison neuve, en une phrase : « le nom du payeur désigne plutôt un client étranger au bail ; la règle exacte est au manuel » ; `payerCustomerName`, le client que cette raison nomme ; après « Une seule raison est rendue », l'ordre **entre les trois confirmations** (AC-3) ; aux définitions de `doubtful_name` et de `old_rent_unknown_payer` : « ne se pose pas quand Kesh attribue le paiement à une personne du bail ou à un autre client », d'où un `contactScore` de `0.5` avec `review` à `null`. `:3285` : seul « ni aucun rapprochement » change ; factures et rappels ne lisent toujours pas ces personnes |

**Modules touchés** : cinq (`kesh-db`, `kesh-reconciliation`, `kesh-api`, `kesh-i18n`,
`frontend/…/reconciliation`). La borne du splitting n'est pas dépassée.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-rent-other-customer` | Le nom du payeur, « { $bank } », ressemble à celui de votre client { $payer }, qui n'est pas noté dans ce bail. Ce loyer est dû par { $tenant }. | Der Name des Zahlers, «{ $bank }», ähnelt dem Ihres Kunden { $payer }, der in diesem Mietvertrag nicht aufgeführt ist. Diesen Mietzins schuldet { $tenant }. | Il nome di chi ha pagato, «{ $bank }», somiglia a quello del vostro cliente { $payer }, che non è indicato in questo contratto di locazione. Questa pigione è dovuta da { $tenant }. | The payer's name, “{ $bank }”, resembles that of your customer { $payer }, who is not listed on this lease. This rent is owed by { $tenant }. |
| `reconciliation-review-confirm-rent` | Ce paiement règle bien ce loyer | Diese Zahlung begleicht diesen Mietzins | Questo pagamento salda proprio questa pigione | This payment does settle this rent |

La phrase dit « ressemble » pour un nom identique comme pour un nom douteux : elle n'affirme jamais qui a payé, et reste vraie pour la
cliente « Ann » devant le payeur « Susanna Weber ».

## Tests et mutations

- **`kesh-reconciliation`**, unitaires du verdict :
  - `nom_le_plus_precis` : la table des noms, ligne par ligne ;
  - `personne_du_bail_reconnue`, le locataire étant à `0.5` ;
  - `locataire_douteux_inconnu`, avec un client absent à note positive ;
  - `client_absent_au_nom_douteux` : seul, puis face à une personne du bail douteuse et un locataire à zéro ;
  - `personne_du_bail_douteuse_ne_dispense_pas` et `personne_du_bail_douteuse_et_cliente_n_est_pas_un_tiers`, le
    locataire étant à **zéro** (à `0.5`, le cas b masquerait M16) ;
  - `client_retenu` : les mots communs, la note, les mots en trop, le plus petit identifiant, un cas pour chacun ;
  - `nom_vide_inconnu` ;
  - `noms_des_contacts_prepares_une_fois` (compteur `NAME_WORDS_CALLS`), sur le **verdict seul**, sans `propose_matches` : une découpe
    du nom du payeur par transaction, une par contact pour la page ; `noms_decoupes_une_fois` borne `propose_matches` et reste
    vert, inchangé.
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
  - `decompte_de_charges_paye_par_un_autre_client_rien` : décompte du bail de Duval (`lease_id` posé, `lease_kind` de charges), au
    montant exact, avec un loyer dans la même page : `null` ;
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
| M13 : comparaison des mots communs retirée, le bail à `1.0` l'emporte toujours | `nom_le_plus_precis`, Muller Sàrl |
| M14 : une note de `0.5` au bail dispense | `personne_du_bail_douteuse_ne_dispense_pas` |
| M15 : montant exact non exigé | `loyer_a_trois_centimes_payeur_client_inchange` |
| M16 : personnes du bail non écartées des clients | `personne_du_bail_douteuse_et_cliente_n_est_pas_un_tiers` |
| M17 : à égalité, l'absent l'emporte toujours | `nom_le_plus_precis`, homonymes |
| M18 : à égalité, le bail l'emporte toujours | idem, Muller SA |
| M19 : « en entier » lu sur la chaîne | idem, MUSTER HANS et Hans Mueller |
| M20 : cas b retiré | `locataire_douteux_inconnu` |
| M21 : un des quatre départages du client nommé retiré | `client_retenu` |
| M22 : en a), clients absents limités à `1.0` | `nom_le_plus_precis`, Muller SARL Lausanne |
| M23 : égalité étendue aux absents à `0.5` | idem, Anna Muller |
| M24 : condition « loyer » écrite `lease_id` présent | `decompte_de_charges_paye_par_un_autre_client_rien` |
| M25 : montant exact non exigé, loyer payé en moins | `loyer_paye_en_moins_payeur_inchange` |
| M26 : un client qui a une facture éloignée n'est plus lu | `client_connu_avec_une_facture_eloignee_se_confirme` |
| M27 : « autre client » jugé avant le loyer disputé | `client_connu_avec_sa_facture_proche_ou_son_loyer_choix` |
| M28 : un loyer à frais de rappel n'est plus jugé | `loyer_et_frais_de_rappel_payes_par_un_autre_client_se_confirme` |
| M29 : les noms se lisent même sans loyer dans la page | `page_sans_loyer_ne_lit_aucun_nom` |
| M30 : la question d'une confirmation non retenue (sept variantes) | `row-review.test.ts`, « la question d'une confirmation » |

## Manuel (`.tex` seulement, les PDF à la release)

`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` :

- § *Un loyer, et plusieurs factures possibles* (après `R3329`, `:144`) — la règle, écrite **une fois** ; tout le reste du manuel y
  renvoie. Texte à reprendre :
  - Quand un paiement au montant exact d'un loyer ne porte ni la référence QR ni le numéro complet de la facture, Kesh compare le nom
    du payeur à ceux du **bail** (le locataire et les *Personnes du bail*, quel que soit leur rôle) et à ceux de vos **autres clients**
    (case *Client* cochée, archivés compris). « Reconnu » et « douteux » : `sec:nom-du-payeur`.
  - **Quelqu'un au bail est reconnu** : Kesh ne demande rien, sauf si un autre client, reconnu ou douteux, désigne mieux le payeur,
    c'est-à-dire :
    - celui dont le nom a le plus de mots communs avec le payeur l'emporte : « Muller Sàrl, Lausanne » désigne votre cliente « Muller
      Sàrl », non le locataire « Muller » ;
    - à égalité, Kesh vous demande si l'autre client est reconnu et qu'aucun des noms du bail à égalité n'est en entier dans celui du
      payeur, quels que soient l'ordre et les accents : « Muller » seul peut être « Muller Sàrl », au bail, ou « Muller SA » ;
    - à égalité dans les autres cas, le bail l'emporte. Ainsi, Kesh ne distingue pas deux fiches de même nom, si la banque écrit
      ce nom en entier.
  - **Personne au bail n'est reconnu, et le nom du locataire est douteux** : vous cochez *C'est bien ce client*, comme d'habitude.
  - **Personne au bail n'est reconnu, et le nom du locataire ne compte pas** : Kesh vous demande si un autre client est reconnu ou
    douteux ; sinon, le payeur est inconnu.
  - Quand Kesh hésite avec un autre client, la ligne nomme le payeur, ce client et le locataire ; cochez *Ce paiement règle bien ce
    loyer*, ou prenez une autre facture.
  - La règle ne vaut ni pour un décompte de charges ni pour une facture ordinaire.
  - Exemple du couple : bail au nom de « Hans und Anna Muster », et une fiche client « Anna Muster ». Le paiement d'Anna se confirme.
    Notez-la dans le bail.
  - Entre des loyers égaux de baux différents, que ni numéro ni nom de locataire ne départage, Kesh fait choisir, même si une personne
    du bail paie.
- `R3329` (`:144`) — « rien ne dit qui paie » : renvoyer à la règle, le payeur pouvant aussi être une personne du bail ou un autre
  client.
- `R3331` (`:148`), l'exemple — le nouveau locataire dont aucune facture n'est validée n'est pas encore client pour Kesh, sauf si la
  case est cochée : il reste un payeur inconnu. Raison de plus de valider d'abord les loyers du mois.
- § *Une ligne qui attend votre réponse* — son introduction (`:191`) annonce deux causes : ajouter la troisième, avec un renvoi à la
  règle ; `R2068` (`:194`) renvoie à la règle pour les personnes du bail, et porte l'exemple du couple : « Muster Hans und Anna » reste
  douteux pour « Hans Muster », même si « Anna Muster » est notée au bail.
- `R2073` (`:204`) — la confirmation revient à chaque paiement. Pour un nom douteux, écrivez la fiche du locataire comme la banque, ou
  demandez le numéro de la facture. Si le payeur vit dans le logement ou répond du loyer, notez-le dans
  le bail ; sinon, demandez-lui le numéro de la facture dans la communication.

Ailleurs : `factures-recurrentes.tex`, § *Noter les personnes du bail*, `R2191` (`:312`), devenue fausse : Kesh compare aussi le
payeur à ces personnes, pour savoir s'il faut vous demander une confirmation (renvoi à la règle) ; le loyer reste dû par le locataire ;
`mise-a-jour-de-kesh.tex:511`, la liste des cas à confirmer. Marqueurs `R` neufs à la suite du dernier employé.

## Notes de version

- Loyers : quand un paiement au montant exact ne porte ni la référence QR ni le numéro complet de la facture, et que le nom du payeur
  désigne plutôt un client étranger au bail, Kesh demande une confirmation. Il tient compte des personnes notées dans le bail. La règle exacte est au manuel.
- API : une raison de plus dans `review`, `rent_other_customer`, et le champ `payerCustomerName`.

## Recette visuelle

Données inventées, thème clair, hors du dépôt : la ligne à confirmer avant et après la case ; *Accepter* grisé et sa phrase ; la
même ligne avec deux mois du même bail, donc *Choisir une autre facture* ; un conjoint noté au bail, sans geste.

## Tâches

- [x] **T1** — Tests rouges ; commit.
- [x] **T2** — Lectures, champ, `row_review`, guide de l'API ; commit.
- [x] **T3** — Écran, quatre langues, gardes d'inventaire ; commit.
- [x] **T4** — Manuel ; commit.
- [ ] **T5** — Mutations, recette visuelle, gate complet (`kesh-db` touché), E2E complet, Dev Agent Record. *Restent le gate complet et
  l'E2E complet, à l'orchestrateur.*

## Dev Notes

- **Angles morts assumés** :
  - l'IBAN du payeur n'est pas lu ; un nom que la banque écrit trop différemment reste inconnu ;
  - un client absent au nom court (« Martin » dans « Martin Dupont », « Ann » dans « Susanna Weber ») ressemble à un payeur inconnu :
    une confirmation de trop. En
    sens inverse, un payeur **que Kesh ne connaît pas** et dont le nom contient celui du locataire passe pour lui, comme aujourd'hui ;
  - un client qui a exactement le nom du locataire ou d'une personne du bail passe pour elle, sans confirmation, si la banque écrit tous
    les mots de ce nom ;
  - une fiche archivée au nom « Hans Muster », le locataire étant noté « Hans Muster-Rossi », fait confirmer chaque mois si la banque
    écrit « Hans Muster » ; un mot de l'adresse du payeur compte comme un mot de son nom ;
  - le locataire au nom douteux passe avant un client absent reconnu avec certitude (cas b) : le paiement se confirme, mais la phrase ne
    nomme pas ce client ;
  - **énumération des noms** (transcription en Python, 149 432 combinaisons distinctes d'un payeur, d'un locataire et d'un client
    absent : 13 noms, accents, « ue », forme juridique, ordre inversé, second prénom, localité et rue, doublon de fiche).
    *Le payeur est le client absent, et rien n'est demandé* : 9910 cas sur 69 240, dont 9789 où le client a la note `0` ; Kesh ne le
    reconnaît pas, limite de la 116-6. Dans 329 de ceux-ci, il avait pourtant plus de mots communs qu'un locataire reconnu : fiche avec
    un second prénom que la banque remplace par une localité (« Rossi Marco Lausanne », cliente « Marco Antonio Rossi », locataire
    « Rossi »). Restent 121 cas où il est reconnu ou douteux, sans plus de mots communs : second prénom présent d'un seul côté
    (« Anna Muller » pour « Anna Maria Muller », au bail « Hans und Anna Muller »), ou locataire nommé comme la rue du payeur.
    *Le payeur est le locataire, et la confirmation neuve se pose* : 1730 cas sur 80 192, **tous** avec un locataire que son nom ne
    fait plus reconnaître (note `0`). Dans cette énumération, où la banque écrit toujours un nom
    complet, un locataire reconnu n'est jamais confirmé ;
  - un garant qui loue un autre objet au même loyer, non encore validé, se voit proposer sans geste le loyer du bail qu'il garantit ;
  - une personne notée au bail de l'appartement, et cliente, qui paie la place de parc d'un **autre** bail du même locataire reçoit une
    confirmation ;
  - un loyer payé **en moins** par « Muller Sàrl » pour « Muller » suit la règle d'aujourd'hui (`sec:loyer-paye-en-moins`) ;
  - aucun test ne compte les lectures de l'AC-5 : « une fois par page » tient à la structure (un seul appel de `RentPayerNames::load`,
    hors de la boucle des transactions) ; une page sans aucune facture ne lit pas les noms, c'est testé (M29) ; une page de factures ordinaires tient au filtre `lease_kind = 'rent'`, sans test propre ;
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

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6.

### Debug Log References

Contrôles joués sur la station le 2026-12-29, base et cible cargo propres à la story (journaux : `kesh-gate-logs/e116/116-2c/`) :

- **Rouge d'abord** : 14 des tests neufs du serveur en échec sur les fonctions vides ; à l'écran, la phrase neuve en échec avant son code.
- **Serveur** : `kesh-reconciliation`, `kesh-api`, `kesh-i18n` et `kesh-db` (`reconciliation_repository` seul), 6535 tests, dont les quatre
  gardes demandées : 6534 verts, 1 rouge, `mcp_journal_e2e` `appel_abandonne_journalise`, test à délais fixes que la story ne touche pas ;
  station chargée, cause non établie ; son binaire rejoué trois fois, 7 verts à chaque fois ; `fmt` et `clippy --workspace --all-targets -D warnings` verts.
- **Écran** : `npm run check` sans erreur, `lint-i18n-ownership` et `build` verts. Vitest complet : 13594 verts. Un premier passage avait
  un échec, `e2e-selecteurs-traduits` : la spec Playwright visait un libellé traduit ; corrigé.
- **Playwright** : `reconciliation-rent-choice.spec.ts`, 5 verts.
- **Mutations** : M1 à M24, toutes rouges sur le test attendu ; M10 et M21 jouées dans chacune de leurs variantes (deux et quatre).
- **Manuel** : les deux manuels se construisent, sans renvoi indéfini (PDF non commités).
- **Captures** (`captures/`, regardées) : `116-2c-autre-client-avant`, `116-2c-autre-client-apres`, `116-2c-deux-mois`,
  `116-2c-conjoint-au-bail`.

**Non joués** : le gate complet (`kesh-db` est touché : obligatoire) et l'E2E complet.

**Après la revue de code, passe 1**, mêmes conditions : `fmt` et `clippy --workspace --all-targets` verts ; `kesh-reconciliation`, `kesh-api`,
`kesh-i18n` et `kesh-db` (`reconciliation_repository` seul), les quatre gardes comprises, 6540 verts ; `npm run check`,
`lint-i18n-ownership` et `build` verts ; Vitest complet, 13600 verts ; `reconciliation-rent-choice.spec.ts`, 5 verts ; les deux
manuels construits, sans renvoi indéfini. M1 à M24 non rejouées : le code de production du serveur n'a pas changé. Gate complet
et E2E complet toujours non joués.

### Completion Notes List

- **Le verdict** est une fonction pure, `rent_payer` ; `RentPayerNames` (`routes/reconciliation.rs`) lit et prépare les noms une fois
  par page, et porte la condition de l'AC-1 (loyer, montant exact, ni référence ni numéro complet).
- **`payer_name_score`** garde ses notes et ses découpes : c'est une enveloppe du noyau `prepared_name_score`.
- **Manuel** : la règle a son propre paragraphe, *Un loyer payé par quelqu'un d'autre* (`sec:loyer-paye-par-un-autre`), dans la section
  prévue, pour que les renvois y mènent droit ; le guide de l'API nomme ce paragraphe. Repères neufs R3439 à R3448.
- **Une confirmation porte sa question** (revue, LOW-4) : la réponse retient la raison du serveur et les noms que la phrase montre
  (`questionOf`, `row-review.ts`). Qu'ils changent au rechargement, et la case se vide, la ligne le dit. Un choix de facture n'en
  dépend pas.
- **Captures** : `animations: 'disabled'` dans la spec, sans quoi *Accepter* paraît encore pâle au moment où il se libère.

### File List

- `crates/kesh-reconciliation/src/matching.rs`, `lib.rs`
- `crates/kesh-db/src/repositories/reconciliation.rs` ; `crates/kesh-db/tests/reconciliation_repository.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`, `reconciliation_vat.rs` ; `crates/kesh-api/tests/reconciliation_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte` et `row-review.ts`, avec leurs tests, `reconciliation.types.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts` ; `frontend/tests/e2e/reconciliation-rent-choice.spec.ts`
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,factures-recurrentes}.tex`,
  `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- fiche 116-2b (annotation), `sprint-status.yaml`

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
- 2026-12-29 — **Validation, passe 2** (Opus, complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW. **Recyclage déclaré** : V1, L1 et L2 naissent
  de la remédiation de la passe 1 (le « nom exact » se trompait dans les deux sens). La variante simple a été proposée à Guy, qui a
  choisi la variante fine (D4) et gardé la confirmation du nom douteux (D5). AC-1 : une comparaison du nombre de mots communs remplace les six cas ;
  table des noms, contrôlée sur une transcription en Python, non sur le code Rust. Ajouts de rédaction : à égalité, un nom du bail
  incomplet chez le payeur se confirme (O6), ce qui rend inutile le compte des mots absents ; une personne du bail douteuse n'arrête pas la comparaison avec les clients absents. LOW traités en un
  lot : découpes et scission de `payer_name_score`, mutations M17 à M21, « ressemble » dans les quatre langues, guide de l'API,
  doc-comment du type, manuel. Passe 3 à faire.
- 2026-12-29 — **Validation, passe 3** (Sonnet, complète) : 0 CRITICAL, 1 HIGH, 1 MEDIUM, 5 LOW. **Recyclage** : trois passes de suite sur
  le même défaut, un nom plus précis que celui du bail et passé sans geste ; H1 naît de la remédiation de la passe 2. Guy a choisi la
  variante fine (D4) en connaissance de cause. H1 : un client absent seulement douteux l'emporte s'il a plus de mots communs. M1 : « en
  entier » défini une fois, sur les mots. Table portée à 24 lignes et énumération de 149 432 combinaisons, exceptions aux angles morts.
  LOW en un lot : M19 réécrite, M22 à M24, montage de M16, décompte de charges, trois règles au manuel, borne des découpes. Contrôles sur
  la transcription Python seulement, aucun test Rust. Passe 4 à faire.
- 2026-12-29 — **Validation, passe 4** (Opus, ciblée) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW. La règle, la table et les tests du verdict
  sont confirmés ; texte seul corrigé. M1 : manuel et O6 alignés sur l'AC-1 a), et les formulations trop larges du même genre reprises
  (O2, O4, AC-6, AC-7, déroulé du conjoint, guide de l'API, `R3329`, `R2191`, notes de version, tableau de l'epic). L1 : la borne des
  découpes ne vaut que pour le verdict. **Tendance** (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/5/7, 0/0/2/7, 0/1/1/5, 0/0/1/1. Passe 5
  ciblée à faire.
- 2026-12-29 — **Validation, passe 5** (Sonnet, ciblée) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW ; règle, table et tests confirmés. Les
  passes 4 et 5 recyclaient sur les redites de la règle : l'AC-1 en est désormais la seule formulation complète, le manuel la version
  lisible, écrite une fois, et tous les autres sites disent une phrase générale avec un renvoi. **Tendance**
  (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/5/7, 0/0/2/7, 0/1/1/5, 0/0/1/1, 0/0/1/3. Passe 6 ciblée à faire.
- 2026-12-29 — **Validation, passe 6** (Haiku, ciblée) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, après reclassement de M1 (O6) en LOW par
  l'orchestrateur : l'AC-1 a), à laquelle O6 renvoie, est juste. **Tendance** (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/5/7, 0/0/2/7, 0/1/1/5,
  0/0/1/1, 0/0/1/3, 0/0/0/5. Validation terminée. Les cinq LOW sont corrigés à l'étape 0 du développement : O6, le déroulé du vieux
  loyer, deux phrases du texte du manuel, les notes de version. Prémisses de l'état des lieux relues au code le même jour, à
  `5c7a648b0` : justes.
- 2026-12-29 — **Développement** (Opus) : règle, API, écran, quatre langues, manuel, mutations et captures. La règle de l'AC-1 est codée
  telle quelle ; aucune contradiction au code. Revue de code à faire.
- 2026-12-29 — **Revue de code, passe 1** (complète) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW, tous fondés, corrigés en un lot ; AC-1
  inchangée. LOW-1 et LOW-2 : trois phrases du manuel (R3327, R3329, R2068) bornées au montant exact ou renvoyées à la règle. LOW-3 :
  guide de l'API. LOW-4 : une confirmation ne vaut que pour la question posée. LOW-5 : en-tête de la page, « confirmer la
  proposition », en quatre langues. LOW-6 : lecture des noms sans loyer testée, « une fois par page » déclaré angle mort. LOW-7 :
  quatre tests. Mutations M25 à M30, toutes rouges. Passe 2 ciblée à faire.
- 2026-12-29 — **Revue de code, passe 2** (Opus, ciblée sur la remédiation) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, tous au texte (message
  « … a changé », R2072, angle mort de M29), corrigés par l'orchestrateur. **Revue terminée** ; tendance au-dessus de LOW : 0, 0 (Sonnet,
  Opus). Gate complet et E2E complet à jouer sur la branche des loyers réunie.
