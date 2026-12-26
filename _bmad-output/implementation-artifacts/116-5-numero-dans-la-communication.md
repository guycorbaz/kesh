# Story 116-5 : numéro dans la communication, nom du payeur

Status: draft (fiche rédigée ; validation à ouvrir ; coupe proposée, Q11)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources : décisions du Project Lead du
2026-12-26, `epic-116-reglement-loyers.md`, le code relu à cette tête. Les questions portent les numéros du fichier
d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire). Branche :
`story/116-5-numero-dans-la-communication`. **Aucune migration.** Dépend de : rien dans l'Epic 80. Bloque : 116-2a et
116-2b, qui réemploient l'identité du payeur et la ligne en attente d'un geste.

## Ce qui est déjà décidé

- **D1** — Le rapprochement lit aussi la **communication libre** du virement. Il n'y reconnaît qu'un numéro de facture
  **complet**, bordé de séparateurs : ni préfixe, ni fragment.
- **D2** — La comparaison du **nom du payeur** devient plus souple : mots dans n'importe quel ordre, accents ignorés, ü et
  ue équivalents.
- **D3** — Un nom reconnu par cette seule comparaison est **douteux** : la ligne montre les deux noms, et l'utilisateur
  tranche avant l'acceptation. Un nom reconnu comme aujourd'hui ne change pas.
- **D4** — Deux contacts aux mêmes mots (père et fils, homonymes) : toujours un choix.
- **D5** — Tout cela vaut pour **toutes les factures client**, loyers ou non.

## Story

En tant qu'utilisateur,
je veux que Kesh reconnaisse un paiement par le numéro écrit dans sa communication ou par le nom du payeur, même écrit
autrement, et me demande mon avis dans le doute,
afin de rapprocher la bonne facture sans la chercher ni me tromper de client.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

### La communication et la référence

- **Importée, jamais lue.** `bank_transactions.details` reçoit les `Ustrd` du CAMT, joints par une espace, à défaut le
  texte de l'écriture bancaire (`kesh-import/src/camt053/mod.rs`), ou la colonne de détails du CSV si le profil en a une.
  `propose_matches` (`kesh-reconciliation/src/matching.rs`) ne la lit pas.
- **Kesh y écrit pourtant le numéro** : le message de la QR-facture est « Facture F-… » (`qr_unstructured_message`,
  `invoice_pdf_service.rs`), et son commentaire dit que « le rapprochement lit le numéro par contenance ». C'est faux
  aujourd'hui pour qui n'a pas de QR-IBAN.
- **Un champ en masque un autre** : `coalesce(reference, end_to_end_id, transaction_id)` ne garde que le premier non vide.
  Une référence de la banque ou `NOTPROVIDED` cache un numéro écrit plus loin.
- **La note pleine se donne sur un fragment** : `reference_score` rend `1.0` si la référence contient le numéro **ou
  l'inverse**. Une référence « 1 » ou « 2026 » désigne donc toutes les factures de l'année ; « F-2026-12 » désigne aussi
  « F-2026-1 ».
- Les numéros suivent un format libre (`invoice_format.rs`) : lettres, chiffres, `- _ / . #`, blancs ; par défaut
  `F-{YEAR}-{SEQ:04}`. Un format sans lettre est permis (`{YEAR}{SEQ:04}`).
- `TransactionSummary` (`routes/reconciliation.rs`) ne porte pas la communication : l'écran ne la montre pas.

### Le nom

- `contact_score` rend `1.0` si l'un des deux noms contient l'autre, après `trim` et minuscules, sinon `0.0`. « Müller
  Anna » ou « Anna Muller » ne reconnaît pas « Anna Müller ».
- `Contact` porte `contact_type` (`Personne`, `Entreprise`), `name`, et pour une personne `first_name` et `last_name`.
- Le nom du client n'est pas affiché sur la ligne d'une facture client ; `contact_name` est pourtant dans la réponse, et
  `counterparty_name` dans la transaction.

### Le reste

- **Un seul point d'entrée** : proposition, garde des règles et acceptation appellent toutes `propose_matches`. La note de
  référence est propre à chaque sorte de facture (`MatchableDocument`), la note de contact est commune.
- **Une ligne attend déjà un geste** dans un cas, l'écart à traiter : `isUntreatedGap` (`proposal-gap.ts`) commande le
  bouton grisé, la phrase et le dernier contrôle d'`onAccept`.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`.

**Coupe proposée, non faite (Q11).** Deux sujets : le **numéro** (AC-1 à AC-9, AC-19), petit et presque sans écran ; le
**nom** et la ligne en attente (AC-10 à AC-18). La coupe laisserait le numéro à la 116-5 et porterait le nom dans une
116-6.

## Critères d'acceptation

### Le numéro

1. **AC-1 — Fonction pure `cites_number(text, number)`** dans `matching.rs`. Casse indifférente ; suites de blancs
   ramenées à une espace, des deux côtés. Vraie si `number` figure en entier dans `text`, et si, **avant comme après** :
   - le caractère voisin n'est ni une lettre ni un chiffre ;
   - si ce voisin est l'un de `- _ / . #`, le caractère suivant dans la même direction n'est ni une lettre ni un chiffre.

   « F-2026-1. » cite F-2026-1 ; « F-2026-12 », « F-2026-1/2 » et « AF-2026-1 » non.
2. **AC-2 — Numéros reconnaissables** : **au moins une lettre** et six lettres ou chiffres en tout. « 2026-12 » est aussi
   un mois, « 20260112 » une date, « F1 » peut être n'importe quoi : ces numéros ne se cherchent pas dans un texte. Un
   numéro plus court ou sans lettre garde les règles de la référence.
3. **AC-3 — Où l'on cherche** : `reference`, `end_to_end_id`, `transaction_id` et `details`, **chacun pour soi**. Un seul
   suffit pour la note `1.0`. Une référence sans rapport ne masque donc plus rien.
4. **AC-4 — La référence QR prime.** Si la référence retenue est une QRR valide, elle juge seule, comme aujourd'hui : la
   communication n'est pas lue, même si la QRR désigne une autre facture ou un autre créancier.
5. **AC-5 — Sinon, la meilleure note l'emporte** entre la règle actuelle et le numéro cité.
6. **AC-6 — Plusieurs numéros** dans un même texte : chaque facture citée reçoit la note pleine. Le montant départage,
   puis l'ordre d'imputation. Kesh ne somme rien.
7. **AC-7 — Garde des règles d'affectation** : une facture citée, ou au nom douteux, que le paiement dépasse de 1 à
   5 centimes retient la règle, comme si la référence la désignait, à la proposition et à l'acceptation.
8. **AC-8 — Le reste ne bouge pas** : poids des notes, montant, fenêtre de dates. Numéro et nom **classent** des factures
   déjà candidates ; ils n'en ajoutent aucune. Les **factures fournisseur** gardent leurs règles, nom compris.
9. **AC-9 (selon Q10)** — Si la réponse est oui : pour une facture client, la note pleine de la référence exige une QRR,
   un numéro cité, ou l'**égalité** de la référence et du numéro ; une simple contenance tombe à `0.5`. Si elle est non :
   `MatchProposal` porte un champ `designated` (QRR, numéro cité ou égalité), lu à la place de la note par l'AC-13 et par
   les 116-2a et 116-2b.

### Le nom

10. **AC-10 — Mots d'un nom**, fonction pure `name_words` : minuscules ; accents retirés ; `ß` devient `ss`, `œ` `oe`, `æ`
    `ae` ; puis `ae`, `oe`, `ue` ramenés à `a`, `o`, `u` ; tout ce qui n'est ni lettre ni chiffre sépare. « Müller »,
    « Mueller » et « Muller » donnent le même mot.
11. **AC-11 — Nom douteux** : `contact_score` vaut `0.5` quand la règle actuelle échoue et que **tous les mots du contact**
    figurent, en mots entiers, parmi ceux du payeur, autant de fois. Pour une personne, prénom et nom ; à défaut, `name`.
    Deux mots au moins. Des mots en plus chez le payeur (second titulaire, localité) ne gênent pas. L'inverse ne vaut pas :
    « Müller » seul ne reconnaît pas « Anna Müller » par cette règle.
12. **AC-12 — Même règle pour une entreprise**, forme juridique comprise : « Muller Sarl » reconnaît « Müller Sàrl », non
    « Müller SA ». C'est la variante la plus simple, et sans danger : elle ne produit qu'un doute.

### La ligne en attente d'un geste

13. **AC-13 — Champ additif `review`** sur la proposition : `null`, ou `{ kind, reason, invoiceIds }`. Une fonction pure,
    `row_review(candidates)`, en est la seule définition ; la 116-2b y ajoute ses raisons. Ici, pour un crédit dont la
    première candidate est une facture client :
    - `choose` / `same_name` : elle est reconnue par son nom, ferme ou douteux, et la facture d'un **autre contact aux
      mêmes mots** est aussi candidate ; `invoiceIds` les liste ;
    - `confirm` / `doubtful_name` : sa note de contact vaut `0.5` ; `invoiceIds` liste toutes les factures client
      candidates.

    `choose` prime sur `confirm`. **Aucun des deux** si la référence QR ou le numéro complet désigne la première
    candidate : le paiement dit alors quelle dette il règle, et le nom ne fait plus doute.
14. **AC-14 — Un seul mécanisme à l'écran**, `awaitingGesture(p, state)` : l'écart non traité (`isUntreatedGap`, inchangé),
    un choix à faire, une confirmation à donner. Il commande seul le bouton grisé, la phrase et le dernier contrôle
    d'`onAccept`. Une ligne en attente ne part pas dans un lot ; décochée, elle ne retient pas les autres. *Rejeter*,
    *Régler des factures…* et le rapprochement manuel restent offerts.
15. **AC-15 — Confirmer** : la ligne montre **les deux noms**, celui de la banque et celui du contact, et une case « C’est
    bien ce client ». Si d'autres factures sont candidates, *Choisir une autre facture* ouvre la liste.
16. **AC-16 — Choisir** : un bouton radio par facture (client, date ou période, montant dû, échéance), triées par nom, puis
    date, puis identifiant. Pour des noms identiques, le numéro de client et la localité les distinguent. Rien n'est coché
    ni mis en évidence, aucune note n'est affichée. Clavier et légende de groupe. Un choix vaut confirmation.
17. **AC-17 — `withChoice(proposal, invoiceId)`** met la facture choisie en tête : rendu, écart, frais, envoi et compte
    rendu suivent sans autre changement. Geste modifiable avant l'envoi, perdu au rechargement, annulé si la facture n'est
    plus candidate.
18. **AC-18 — L'acceptation du serveur n'exige pas de preuve du geste** : elle exécute la facture nommée. Le guide de l'API
    dit de ne pas accepter `candidates[0]` quand `review` est posé.

### Affichage

19. **AC-19 — La communication s'affiche** sur la ligne : champ additif `details` de `TransactionSummary`, texte brut
    échappé, coupé à deux lignes, le texte entier accessible au clavier. Rien si elle est vide.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-transaction-details` | Communication : { $text } | Mitteilung: { $text } | Comunicazione: { $text } | Message: { $text } |
| `reconciliation-review-doubtful-name` | Le nom du payeur ne correspond pas exactement. Banque : { $bank }. Client : { $contact }. | Der Name des Zahlers stimmt nicht genau überein. Bank: { $bank }. Kunde: { $contact }. | Il nome di chi ha pagato non corrisponde esattamente. Banca: { $bank }. Cliente: { $contact }. | The payer’s name does not match exactly. Bank: { $bank }. Customer: { $contact }. |
| `reconciliation-review-confirm` | C’est bien ce client | Es ist dieser Kunde | È proprio questo cliente | This is the right customer |
| `reconciliation-review-same-name` | Plusieurs clients portent ce nom. Choisissez la bonne facture. | Mehrere Kunden tragen diesen Namen. Wählen Sie die richtige Rechnung. | Più clienti hanno questo nome. Scegliere la fattura giusta. | Several customers have this name. Choose the right invoice. |
| `reconciliation-review-other` | Choisir une autre facture | Andere Rechnung wählen | Scegliere un’altra fattura | Choose another invoice |
| `reconciliation-review-missing` | Certaines lignes attendent votre choix ou votre confirmation. | Einige Zeilen warten auf Ihre Auswahl oder Bestätigung. | Alcune righe attendono una scelta o una conferma. | Some lines are waiting for your choice or confirmation. |
| `reconciliation-review-option` | { $client }, { $period }, { $due } dû, échéance { $dueDate } | { $client }, { $period }, { $due } geschuldet, fällig am { $dueDate } | { $client }, { $period }, { $due } dovuto, scadenza { $dueDate } | { $client }, { $period }, { $due } due, payable by { $dueDate } |

## Tests et mutations

- **`kesh-reconciliation`**, numéro : `numero_complet_dans_la_communication` ; `numero_plus_long_non_reconnu` (F-2026-1 et
  F-2026-12, dans les deux sens) ; `ponctuation_de_fin_admise` ; `suffixe_apres_barre_refuse` ;
  `numero_sans_lettre_non_cherche` ; `numero_court_non_cherche` ; `casse_et_blancs_indifferents` ;
  `texte_non_ascii_autour_du_numero` ; `reference_sans_rapport_ne_masque_plus` (`NOTPROVIDED`, référence bancaire) ;
  `qrr_d_une_autre_facture_prime` ; `deux_numeros_cites` ; `fournisseur_inchange`. Les tests existants gardent leurs
  attentes, sauf ceux que l'AC-9 nomme.
- **`kesh-reconciliation`**, nom : `ordre_des_mots_indifferent` ; `muller_mueller_muller_equivalents` ;
  `sous_chaine_reste_ferme` ; `un_mot_manquant_non_reconnu` ; `mot_partiel_non_reconnu` (« Annabelle » pour « Anna ») ;
  `mots_en_plus_admis` ; `contact_d_un_seul_mot_jamais_douteux` ; `entreprise_forme_juridique_exigee`.
- **`kesh-api`**, unitaires de `row_review` : `nom_douteux_a_confirmer`, `nom_ferme_rien`,
  `numero_ou_qrr_leve_le_doute`, `homonymes_choix`, `homonymes_fermes_choix`,
  `meme_contact_deux_factures_rien`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `facture_citee_passe_devant_un_montant_egal` (proposition puis
  acceptation), `facture_citee_trop_payee_retient_la_regle`, `nom_douteux_accepte_apres_confirmation`,
  `communication_dans_la_reponse` ; imports CAMT (`Ustrd` simple et multiple) et CSV avec et sans colonne de détails.
- **Vitest** : `row-review.test.ts` (`awaitingGesture`, table des trois gestes ; `withChoice`, choix perdu),
  `ReconciliationProposals.test.ts` (communication affichée, vide, balises échappées ; deux noms ; *Accepter* grisé puis
  actif ; lot mixte). **Playwright** : `reconciliation-message-number.spec.ts`, `reconciliation-payer-name.spec.ts`.
- Aucun test de concurrence : les règles sont pures, l'acceptation garde ses verrous.

| Mutation | Test qui rougit |
|---|---|
| M1 : simple contenance dans la communication | `numero_plus_long_non_reconnu` |
| M2 : borne contrôlée d'un seul côté | `numero_plus_long_non_reconnu` (« AF-2026-1 ») |
| M3 : lettre obligatoire retirée | `numero_sans_lettre_non_cherche` |
| M4 : communication lue malgré une QRR | `qrr_d_une_autre_facture_prime` |
| M5 : `details` ajouté en fin de `coalesce` | `reference_sans_rapport_ne_masque_plus` |
| M6 : règles étendues aux fournisseurs | `fournisseur_inchange` |
| M7 : un seul mot commun suffit | `un_mot_manquant_non_reconnu` |
| M8 : note douteuse à `1.0` | `nom_douteux_a_confirmer` |
| M9 : doute gardé malgré le numéro | `numero_ou_qrr_leve_le_doute` |
| M10 : homonymes jugés sur le seul nom douteux | `homonymes_fermes_choix` |
| M11 : `onAccept` sans `awaitingGesture` | `ReconciliationProposals.test.ts`, lot mixte |

## Recette visuelle

Données inventées, hors du dépôt : communication courte, longue, absente ; nom douteux avant et après confirmation ; autre
facture choisie ; homonymes ; lot mixte avec *Accepter* grisé et sa raison.

## Tâches

- [ ] **T0** — Réponses à Q10 et Q11 ; relire `matching.rs` sur la base de la story.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — `cites_number` et la note de référence ; commentaire de `qr_unstructured_message` remis d'accord ; commit.
- [ ] **T3** — `name_words` et la note de contact ; commit.
- [ ] **T4** — `row_review`, `details`, guide de l'API ; commit.
- [ ] **T5** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [ ] **T6 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` (critères « Référence » et « Contact »),
  `faq-et-depannage-utilisateur.tex` (score nul), `facturation.tex` (format de numérotation). Règles visibles : **demandez à
  vos clients d'indiquer le numéro complet de la facture dans la communication** ; où Kesh le cherche ; un numéro
  incomplet ou collé à d'autres caractères n'est pas reconnu, séparer deux numéros par une espace ou une virgule ; un
  numéro sans lettre, ou de moins de six caractères, n'est pas cherché ; la référence QR prime ; plusieurs numéros ; un
  relevé CSV sans colonne de détails n'apporte rien ; comment un nom est reconnu, et quand il est douteux ; ce que la ligne
  demande alors ; les homonymes ; le numéro ou la référence QR lève le doute ; le geste se perd au rechargement ; les
  factures fournisseur ne sont pas concernées ; numéro et nom classent, ils n'ajoutent pas de candidate.
- [ ] **T7** — Mutations, recette visuelle.
- [ ] **T8** — Gate complet, E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Prestataires** : la réconciliation générique refuse les comptes PayPal, Stripe et Wise (`BANK_ACCOUNT_IS_PROVIDER`).
  Leurs `details`, qui portent des codes internes, n'atteignent pas cette règle.
- **Relevés déjà importés** : communication et nom sont déjà en base ; les transactions en attente en profitent.
- **Angles morts assumés** : une faute de frappe, ou un numéro coupé par la banque, n'est pas reconnu ; « F-2026-1/F-2026-2 »
  sans espace non plus ; un document d'un autre créancier peut citer un numéro identique, et le montant reste à vérifier ;
  une QRR rangée derrière une référence non vide n'est pas lue, comme aujourd'hui ; la sous-chaîne actuelle reste ferme,
  « Martin » est donc reconnu dans « Martin Dupont » ; initiales, diminutifs et noms composés écrits à moitié ne sont pas
  reconnus ; un homonyme **sans** facture candidate ne se signale pas.
- **Un effet à connaître** : une facture au montant exact demande une confirmation si le nom est presque le bon, et n'en
  demande pas si le nom est tout autre, comme aujourd'hui ; seuls les loyers y font exception (116-2b).
- **Sauvegarde, export, audit** : rien ne change ; les notes enregistrées à l'audit suivent la nouvelle règle.
- **Périmètre exclu** : lecture d'un mois dans la communication ; mémoire du payeur ; personnes du bail (Q6) ; factures
  fournisseur ; somme de plusieurs factures citées (Epic 117 pour les loyers).

### Écarts entre l'epic et le code

1. La contenance actuelle dans la référence donne la note pleine à un fragment : c'est plus large que ce que la décision
   admet pour la communication (Q10).
2. La communication n'est ni lue ni affichée, alors que la QR-facture de Kesh y met le numéro.

## Questions au Project Lead (numéros de l'epic)

- **Q10** — Un fragment de numéro dans la **référence** ne vaut plus que la demi-note ? **Recommandation : oui.** Sans cela,
  une référence bancaire « 1 » ou « 2026 » passe pour l'identité du payeur, et les choix de la 116-2b ne se posent pas.
  Effet : un numéro sans lettre noyé dans une référence plus longue perd la moitié de ses points ; la facture reste
  proposée si le montant est exact.
- **Q11** — Couper la fiche : 116-5 (numéro) et 116-6 (nom et ligne en attente) ? **Recommandation : oui**, avant la
  validation.

## Notes de version

- Le rapprochement reconnaît le numéro complet d'une facture client dans la communication du virement, et affiche cette
  communication.
- Il reconnaît le nom du payeur dans un autre ordre, sans accents, ou avec « ue » pour « ü ». Dans le doute, il montre les
  deux noms et demande une confirmation.
- API : `details` dans la transaction et `review` dans une proposition de rapprochement ; `contactScore` peut valoir `0.5`.

## Change Log

- 2026-12-26 — Fiche rédigée, sur deux décisions du Project Lead du même jour : numéro dans la communication, nom du
  payeur.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
