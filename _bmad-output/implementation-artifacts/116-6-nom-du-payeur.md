# Story 116-6 : nom du payeur, doute et ligne en attente d'un geste

Status: draft (validation ouverte : passe 1 remédiée le 2026-12-26, passe 2 à lancer)

*Écrite le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources : décisions du Project Lead du
même jour, `epic-116-reglement-loyers.md`, la fiche 116-5, le code relu à cette tête. Les questions portent les numéros du
fichier d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire). Branche : `story/116-6-nom-du-payeur`.
**Aucune migration.** Dépend de : 116-5. Bloque : 116-2a et 116-2b, qui réemploient le nom douteux et la ligne en attente.

## Ce qui est déjà décidé

- **D1** — La comparaison du **nom du payeur** devient plus souple : mots dans n'importe quel ordre, accents ignorés, ü et
  ue équivalents.
- **D2** — Un nom reconnu par cette seule comparaison est **douteux** : la ligne montre les deux noms, et l'utilisateur
  tranche avant l'acceptation. Un nom reconnu comme aujourd'hui ne change pas.
- **D3** — Deux contacts aux mêmes mots (père et fils, homonymes) : toujours un choix. La règle s'étend au payeur dont le nom
  correspond à **plusieurs contacts** (« Martin » et « Martin Dupont ») : dans le doute, Kesh demande.
- **D4** — Cela vaut pour **toutes les factures client**, loyers ou non.

## Story

En tant qu'utilisateur,
je veux que Kesh reconnaisse le nom du payeur même écrit autrement, et me demande mon avis dans le doute,
afin de rapprocher la bonne facture sans me tromper de client.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

- `contact_score` rend `1.0` si l'un des deux noms contient l'autre, après `trim` et minuscules, sinon `0.0`. « Müller
  Anna » ou « Anna Muller » ne reconnaît pas « Anna Müller ».
- `Contact` porte `contact_type` (`Personne`, `Entreprise`), `name`, et pour une personne `first_name` et `last_name`.
- Le nom du client n'est pas affiché sur la ligne d'une facture client ; `contact_name` est pourtant dans la réponse, et
  `counterparty_name` dans la transaction.
- Le nom d'une personne (`name`) est déjà « Prénom Nom », recomposé par `routes/contacts.rs`.
- Une candidate porte le nom du client, le numéro, le reste dû, la date et les frais de rappel. Ni échéance, ni numéro de
  client, ni localité (`ReconciliationCandidate`).
- La ligne montre toujours `candidates[0]` : facture, montant, score, écart. Un écart traité survit au rechargement si sa
  candidate n'a pas changé (`treatmentKey`).
- Le retrait des accents existe en privé dans `kesh-api` (`account_label_key`, `provider_env.rs`) ; `kesh-core::text` a déjà
  la dépendance Unicode, que `kesh-reconciliation` n'a pas.
- La note de contact est **commune** aux factures client et fournisseur (`propose_matches`) ; proposition, garde des règles
  et acceptation l'emploient toutes.
- **Une ligne attend déjà un geste** dans un cas, l'écart à traiter : `isUntreatedGap` (`proposal-gap.ts`) commande le
  bouton grisé, la phrase et le dernier contrôle d'`onAccept`.

## Modules touchés (règle de splitting préventif)

**Cinq** : `kesh-core` (une fonction), `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`. C'est la
borne.

## Critères d'acceptation

### Le nom

1. **AC-1 — Mots d'un nom**, fonction pure `name_words` : accents retirés, lettres décomposées (NFD) comprises, par une fonction
   partagée de `kesh-core::text` que `account_label_key` emploie aussi ; minuscules ; `ß` devient `ss`, `œ` `oe`, `æ`
   `ae` ; puis `ae`, `oe`, `ue` ramenés à `a`, `o`, `u` ; tout ce qui n'est ni lettre ni chiffre sépare. « Müller »,
   « Mueller » et « Muller » donnent le même mot.
2. **AC-2 — Nom douteux** : `contact_score` vaut `0.5` quand la règle actuelle échoue et que **tous les mots du contact**
   figurent, en mots entiers, parmi ceux du payeur, autant de fois. On lit `name` seul, qui porte déjà prénom et nom.
   Deux mots au moins. Des mots en plus chez le payeur (second titulaire, localité) ne gênent pas. L'inverse ne vaut pas :
   « Müller » seul ne reconnaît pas « Anna Müller » par cette règle.
3. **AC-3 — Même règle pour une entreprise**, forme juridique comprise : « Muller Sarl » reconnaît « Müller Sàrl », non
   « Müller SA ». C'est la variante la plus simple, et sans danger : elle ne produit qu'un doute.

### La ligne en attente d'un geste

4. **AC-4 — Champ additif `review`** sur la proposition : `null`, ou `{ kind, reason }`. Une fonction pure, `row_review`, en
   est la seule définition ; la 116-2b y ajoute la règle des loyers. Ici, pour un crédit dont la première candidate est une
   facture client :
   - `choose` / `several_customers` : elle est reconnue par son nom, ferme ou douteux, et une facture d'un **autre contact**,
     reconnu lui aussi (note de contact non nulle), est candidate. Une seule condition couvre les homonymes et les noms
     contenus l'un dans l'autre ;
   - `confirm` / `doubtful_name` : sa note de contact vaut `0.5`.

   `choose` prime sur `confirm`. **Aucun des deux** si la référence QR ou le numéro complet désigne la première
   candidate : le paiement dit alors quelle dette il règle, et le nom ne fait plus doute.
   **Une seule liste**, pour tout choix : toutes les factures client candidates de la ligne. L'écran la tire de `candidates`.
   Celles-ci gagnent `dueDate`, `contactId`, `clientNumber` et `contactCity` (`null` hors facture client).
5. **AC-5 — Un seul mécanisme à l'écran**, `awaitingGesture(p, state)` : l'écart non traité (`isUntreatedGap`, inchangé),
   un choix à faire, une confirmation à donner. Il commande seul le bouton grisé, la phrase et le dernier contrôle
   d'`onAccept`. Une ligne en attente ne part pas dans un lot ; décochée, elle ne retient pas les autres. *Rejeter*,
   *Régler des factures…* et le rapprochement manuel restent offerts.
6. **AC-6 — Confirmer** : la ligne montre **les deux noms**, celui de la banque et celui du contact, et une case « C’est
   bien ce client ». Un nom absent du relevé se dit « non indiqué ». Si d'autres factures sont candidates,
   *Choisir une autre facture* ouvre la liste.
7. **AC-7 — Choisir** : un bouton radio par facture (client, numéro, date, montant dû, échéance), triées par nom, puis date,
   puis identifiant. Pour des noms identiques, le numéro de client et la localité suivent le nom, s'ils existent. Rien n'est
   coché ni mis en évidence, aucune note n'est affichée. Clavier et légende de groupe. Un choix vaut confirmation.
   **Tant que le choix manque**, la ligne ne montre que la phrase et la liste : ni première facture, ni score, ni écart. Ils
   paraissent, pour la facture choisie, une fois le choix fait.
8. **AC-8 — `withChoice(proposal, invoiceId)`** met la facture choisie en tête : rendu, écart, frais, envoi et compte
   rendu suivent sans autre changement. Geste modifiable avant l'envoi. Il survit au rechargement comme un écart traité : gardé
   par transaction et facture (reste dû et frais compris, `treatmentKey`), annulé si elle a changé ou n'est plus candidate.
9. **AC-9 — L'acceptation du serveur n'exige pas de preuve du geste** : elle exécute la facture nommée. Le guide de l'API
   dit de ne pas accepter `candidates[0]` quand `review` est posé.
   **Rôle Consultation** : les noms et la liste se lisent ; ni case, ni boutons.

### Ce qui ne bouge pas

10. **AC-10 — Garde des règles et fournisseurs.** Une facture client au nom douteux, que le paiement dépasse de 1 à
    5 centimes, retient la règle d'affectation comme un nom ferme, à la proposition et à l'acceptation. Le nom
    n'élargit ni le montant ni les dates admis ; une facture lue mais écartée par une note nulle peut apparaître, comme en
    116-5. Les **factures fournisseur** gardent la comparaison actuelle du nom.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-doubtful-name` | Le nom du payeur ne correspond pas exactement. Banque : { $bank }. Client : { $contact }. | Der Name des Zahlers stimmt nicht genau überein. Bank: { $bank }. Kunde: { $contact }. | Il nome di chi ha pagato non corrisponde esattamente. Banca: { $bank }. Cliente: { $contact }. | The payer’s name does not match exactly. Bank: { $bank }. Customer: { $contact }. |
| `reconciliation-review-confirm` | C’est bien ce client | Es ist dieser Kunde | È proprio questo cliente | This is the right customer |
| `reconciliation-review-several-customers` | Le nom du payeur correspond à plusieurs clients. Choisissez la bonne facture. | Der Name des Zahlers passt zu mehreren Kunden. Wählen Sie die richtige Rechnung. | Il nome di chi ha pagato corrisponde a più clienti. Scegliere la fattura giusta. | The payer’s name matches several customers. Choose the right invoice. |
| `reconciliation-review-other` | Choisir une autre facture | Andere Rechnung wählen | Scegliere un’altra fattura | Choose another invoice |
| `reconciliation-review-missing` | Des lignes cochées attendent votre choix ou votre confirmation : répondez, ou décochez-les, avant d’accepter. | Angekreuzte Zeilen warten auf Ihre Auswahl oder Bestätigung: Antworten Sie oder entfernen Sie das Häkchen, bevor Sie annehmen. | Alcune righe selezionate attendono una scelta o una conferma: rispondete o deselezionatele, prima di accettare. | Some checked lines are waiting for your choice or confirmation: answer, or uncheck them, before accepting. |
| `reconciliation-review-option` | { $client }, facture { $number } du { $date }, { $due } dû, échéance { $dueDate } | { $client }, Rechnung { $number } vom { $date }, { $due } geschuldet, fällig am { $dueDate } | { $client }, fattura { $number } del { $date }, { $due } dovuto, scadenza { $dueDate } | { $client }, invoice { $number } of { $date }, { $due } due, payable by { $dueDate } |
| `reconciliation-review-no-name` | non indiqué | nicht angegeben | non indicato | not given |

## Tests et mutations

- **`kesh-reconciliation`**, nom : `ordre_des_mots_indifferent` (note `0.5` affirmée) ; `lettre_decomposee_equivalente` ;
  `muller_mueller_muller_equivalents` ;
  `sous_chaine_reste_ferme` ; `un_mot_manquant_non_reconnu` ; `mot_partiel_non_reconnu` (« Annabelle » pour « Anna ») ;
  `mots_en_plus_admis` ; `contact_d_un_seul_mot_jamais_douteux` ; `entreprise_forme_juridique_exigee`.
- **`kesh-api`**, unitaires de `row_review` : `nom_douteux_a_confirmer`, `nom_ferme_rien`,
  `numero_ou_qrr_leve_le_doute`, `homonymes_choix`, `homonymes_fermes_choix`,
  `nom_contenu_dans_un_autre_choix` (« Martin », « Martin Dupont »), `autre_client_non_reconnu_rien`,
  `meme_contact_deux_factures_rien`.
- **`kesh-reconciliation`**, `nom_fournisseur_inchange`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `nom_douteux_accepte_apres_confirmation`,
  `nom_douteux_trop_paye_retient_la_regle`, `les_candidates_portent_echeance_numero_et_localite`.
- **Vitest** : `row-review.test.ts` (`awaitingGesture`, table des trois gestes ; `withChoice`, choix perdu),
  `ReconciliationProposals.test.ts` (deux noms ; *Accepter* grisé puis actif ; lot mixte ;
  **avant le choix, ni facture, ni score, ni écart** ; geste gardé après rechargement, annulé si le reste dû a changé ; rôle
  Consultation). **Playwright** :
  `reconciliation-payer-name.spec.ts`.
- Aucun test de concurrence : les règles sont pures, l'acceptation garde ses verrous.

| Mutation | Test qui rougit |
|---|---|
| M1 : un seul mot commun suffit | `un_mot_manquant_non_reconnu` |
| M2 : note douteuse à `1.0` | `ordre_des_mots_indifferent` |
| M3 : doute gardé malgré le numéro | `numero_ou_qrr_leve_le_doute` |
| M4 : homonymes jugés sur le seul nom douteux | `homonymes_fermes_choix` |
| M5 : `onAccept` sans `awaitingGesture` | `ReconciliationProposals.test.ts`, lot mixte |
| M6 : règle du nom étendue aux fournisseurs | `nom_fournisseur_inchange` |
| M7 : mêmes mots exigés pour le choix | `nom_contenu_dans_un_autre_choix` |
| M8 : première facture affichée avant le choix | `ReconciliationProposals.test.ts`, avant le choix |
| M9 : geste gardé malgré un reste dû changé | `ReconciliationProposals.test.ts`, après rechargement |

## Recette visuelle

Données inventées, hors du dépôt : nom douteux avant et après confirmation ; autre facture choisie ; homonymes,
avant et après le choix ; rôle Consultation ; lot mixte
avec *Accepter* grisé et sa raison.

## Tâches

- [ ] **T0** — Relire la 116-5 livrée.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — Retrait des accents partagé, `name_words` et la note de contact ; commit.
- [ ] **T3** — `row_review`, champs des candidates, guide de l'API ; commit.
- [ ] **T4** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [ ] **T5 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` (critère « Contact », et une section pour la ligne en
  attente), `faq-et-depannage-utilisateur.tex` (score nul). Règles visibles : comment un nom est reconnu, et quand il est
  douteux ; ce que la ligne demande alors ; un nom qui correspond à plusieurs clients oblige à
  choisir ; le numéro complet ou la référence QR lève le doute ; une ligne
  en attente ne part pas dans un lot ; le geste tient tant que la facture ne change pas ; un nom
  coupé par la banque et écrit dans un autre ordre n'est pas reconnu ; pour une entreprise, la forme juridique compte ;
  les factures fournisseur ne sont pas concernées.
- [ ] **T6** — Mutations, recette visuelle.
- [ ] **T7** — Gate complet, E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Transactions en attente** : le nom est déjà en base ; elles sont notées à neuf à chaque affichage. Aucun rapprochement
  passé ne bouge.
- **Angles morts assumés** : la sous-chaîne actuelle reste ferme, « Martin » est donc reconnu dans « Martin Dupont », sans
  question s'il est le seul client reconnu parmi les candidates ;
  initiales, diminutifs, noms composés écrits à moitié et noms **tronqués** écrits dans un autre ordre ne sont pas reconnus ;
  entre factures ordinaires, un fragment de numéro (0,20) passe encore devant un nom ferme (0,10), sans question ; un homonyme **sans** facture candidate ne se
  signale pas ; des mots en plus peuvent venir d'un autre membre de la famille, d'où la confirmation.
- **Un effet à connaître** : une facture au montant exact demande une confirmation si le nom est presque le bon, et n'en
  demande pas si le nom est tout autre, comme aujourd'hui ; un loyer y fait exception, s'il est disputé
  ou échu depuis plus de 30 jours (116-2b).
- **Sauvegarde, export, audit** : rien ne change ; les notes enregistrées à l'audit suivent la nouvelle règle.
- **Périmètre exclu** : mémoire du payeur (**un appariement automatique propose, il ne crée jamais**) ; personnes du bail
  (Q6) ; factures fournisseur.

## Questions au Project Lead (numéros de l'epic)

Aucune qui bloque. **Q6** (cotitulaire ou conjoint reconnu) reste ouverte, pour l'Epic 117.

## Notes de version

- Le rapprochement reconnaît le nom du payeur dans un autre ordre, sans accents, ou avec « ue » pour « ü ». Dans le doute,
  il montre les deux noms et demande une confirmation ; si le nom correspond à plusieurs clients, il demande de
  choisir.
- API : `review` dans une proposition de rapprochement ; `contactScore` peut valoir `0.5` ; `dueDate`,
  `contactId`, `clientNumber` et `contactCity` dans les candidates.

## Change Log

- 2026-12-26 — Fiche née de la coupe de la 116-5, décidée par le Project Lead (Q11). Critères de la 116-5 d'avant la coupe :
  AC-10 à AC-18 → AC-1 à AC-9 ; part du nom de ses AC-7 et AC-8 → AC-10. Mutations M7 à M11 → M1 à M5 ; M6 neuve.
  **Règle élargie** : `same_name` devient `several_customers`, sur une interaction relevée par la passe 2 de la 116-2a (deux
  loyers partiels de deux locataires au nom proche) ; M7 neuve. 10 critères, 8 tâches (T0 à T7), 7 mutations. Aucune passe de validation encore.
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 2, LOW 8,
  prémisses relues au code, aucun réfuté, tous corrigés. **MEDIUM** : M1, champs ajoutés aux candidates, la période restant à
  la 116-2b ; M2, rien de la première facture avant le choix, M8. **LOW** : geste gardé, M9 (L1) ; phrase du blocage (L2) ;
  test de M2 (L3) ; `name` seul (L4) ; accents dans `kesh-core` (L5) ; nom tronqué (L6) ; portée exacte du nom (L7) ;
  Consultation (L8). **Simplifié** : une seule liste pour tout choix, `invoiceIds` retiré. Après la passe : 10 critères, 8 tâches (T0 à T7),
  9 mutations.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
