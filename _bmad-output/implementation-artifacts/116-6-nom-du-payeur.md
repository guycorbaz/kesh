# Story 116-6 : nom du payeur, doute et ligne en attente d'un geste

Status: done (close le 2026-12-27)

*Écrite le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources : décisions du Project Lead du
même jour, `epic-116-reglement-loyers.md`, la fiche 116-5, le code relu à cette tête. Les questions portent les numéros du
fichier d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire). Branche : `story/116-6-nom-du-payeur`.
**Aucune migration.** Dépend de : 116-5. Bloque : 116-2a et 116-2b, qui réemploient le nom douteux et la ligne en attente.

## Ce qui est déjà décidé

- **D1** — La comparaison du **nom du payeur** devient plus souple : mots dans n'importe quel ordre, accents ignorés, ü et
  ue équivalents.
- **D2** — Dans le doute sur le nom, la ligne montre les deux noms, et l'utilisateur tranche avant l'acceptation. Un nom
  reconnu comme aujourd'hui ne change pas. **Modifiée par D5** pour un seul cas : le nom contenu à l'intérieur d'un mot.
- **D3** — Deux contacts aux mêmes mots (père et fils, homonymes) : toujours un choix. La règle s'étend au payeur dont le nom
  correspond à **plusieurs contacts** (« Martin » et « Martin Dupont ») : dans le doute, Kesh demande.
- **D4** — Cela vaut pour **toutes les factures client**, loyers ou non.
- **D5** (Project Lead, 2026-12-26 au soir) — Un nom reconnu seulement parce qu'il est contenu dans un autre **mot** (« Anna » dans
  « Joanna ») devient **douteux** et se confirme : « il y a un gros risque d'erreur ». Règle à l'AC-2.

**Choix de l'orchestrateur, dit au Project Lead** :

- **O1** — Le nom du payeur écrit dans un autre ordre ou sans accents est reconnu ; un nom voisin peut demander une
  confirmation. La règle entière est à l'**AC-2**, et nulle part ailleurs dans cette fiche. Sans elle, un locataire que sa banque écrit « Nom Prénom » demanderait une
  confirmation chaque mois.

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

## Écarts laissés (charte d'interface, § 14)

`ReconciliationProposals.svelte` n'est pas mis en entier sur la charte : ses écarts, relus au code le 2026-12-26, et leurs
issues sont au tableau de la fiche 116-2a (lignes de ce fichier et de `ScoreBadge.svelte`). S'y ajoute un choix de cette story :
la raison d'un bouton grisé est une phrase visible, non la bulle d'aide que demandent BO7 et CO5 (AC-6, AC-7).

## Modules touchés (règle de splitting préventif)

**Cinq** : `kesh-core` (une fonction), `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`. C'est la
borne.

## Critères d'acceptation

### Le nom

1. **AC-1 — Mots d'un nom**, fonction pure `name_words` : accents retirés, lettres décomposées (NFD) comprises, par une fonction
   partagée de `kesh-core::text` que `account_label_key` emploie aussi ; minuscules ; `ß` devient `ss`, `œ` `oe`, `æ`
   `ae` ; puis `ae`, `oe`, `ue` ramenés à `a`, `o`, `u` ; tout ce qui n'est ni lettre ni chiffre sépare. « Müller »,
   « Mueller » et « Muller » donnent le même mot.
2. **AC-2 — Nom ferme, nom douteux** (O1). **Seul énoncé de la règle.** `contact_score` compare le nom du payeur à `name`, qui
   porte déjà prénom et nom, dans cet ordre :
   1. un des deux noms est vide : `0.0`, comme aujourd'hui ;
   2. **contenance en mots entiers** (D2) : après `trim` et minuscules, l'un des deux noms contient l'autre tel quel, accents
      compris, sans qu'une lettre (son accent compris, même écrit à part) ou un chiffre le prolonge : `1.0`. « Peter Muster » dans « Herr Peter Muster », « Martin » dans
      « Martin Dupont » ;
   3. sinon, les **mots** de l'AC-1, répétitions comprises. Si l'un des deux noms n'a aucun mot : `0.0` ;
   4. les deux noms ont **exactement les mêmes mots** : `1.0`. « Müller Anna » ou « Muller Anna » pour « Anna Müller » ;
   5. `0.5`, douteux, dans deux cas : **tous** les mots du nom le plus court figurent, en mots entiers, dans l'autre, et il en a
      **deux au moins**, « Müller Anna, Rossi Marc » pour « Anna Müller », « Muller Anna » pour « Anna Maria Müller » ; ou l'un des
      deux noms contient l'autre tel quel, mais **à l'intérieur d'un mot** (D5), « Anna Rossi » dans « Joanna Rossi » ;
   6. sinon : `0.0`. « Muller » seul, ou « Müller Marc », pour « Anna Müller » ; « Rossi Jean Müller » pour « Anna Müller Rossi »,
      malgré deux mots communs.
3. **AC-3 — Même règle pour une entreprise**, forme juridique comprise : « Muller Sarl » reconnaît « Müller Sàrl », non
   « Müller SA ».

### La ligne en attente d'un geste

4. **AC-4 — Champ additif `review`** sur la proposition : `null`, ou `{ kind, reason }`. Une fonction pure, `row_review`, en
   est la seule définition ; la 116-2b y ajoute la règle des loyers. Ici, pour un crédit dont la première candidate est une
   facture client :
   - `choose` / `several_customers` : elle est reconnue par son nom, ferme ou douteux, et une facture d'un **autre contact**,
     reconnu lui aussi (note de contact non nulle), est candidate. Une seule condition couvre les homonymes et les noms
     contenus l'un dans l'autre. Le montant n'entre pas en compte, même exact pour l'un des deux : c'est voulu, Kesh demande en
     cas de doute ;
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
   bien ce client ». Un nom absent du relevé se dit « non indiqué ».
   Cette phrase est aussi la raison d'*Accepter* grisé : le bouton, commun à la liste, désigne par `aria-describedby` la phrase
   générale (`reconciliation-review-missing`) et celle de chaque ligne cochée qui attend. Si d'autres factures sont candidates,
   *Choisir une autre facture* ouvre la liste.
7. **AC-7 — Choisir** : la liste s'ouvre dans le **panneau de la ligne** (celui de l'écart, un seul ouvert à la fois,
   dont l'état porte désormais la transaction **et** le genre du panneau), par *Choisir la facture* ou *Choisir une autre
   facture*. Un bouton radio par facture (client, numéro, date, montant dû, échéance), triées par nom, puis date, puis identifiant ; le panneau défile quand
   la liste est longue. Pour des noms identiques, le numéro de client et la localité suivent le nom, s'ils existent,
   dans la liste comme sur la ligne une fois le choix fait. Au choix
   obligatoire, rien n'est coché ni mis en évidence ; aucune note n'est jamais affichée.
   La facture en cours n'est cochée que si un choix existe déjà ; seule exception, le loyer proposé, au choix facultatif de la
   116-2b. En tête, **une phrase visible**, `reconciliation-review-legend`, sert de légende au groupe et de raison au bouton
   grisé, reliée à lui par `aria-describedby` ; pas de bulle, un bouton désactivé ne prenant pas le focus.
   **Un geste explicite** : le pied porte *Annuler*, puis *Choisir la facture* (BO1), grisé tant que rien n'est coché. Cocher ne
   choisit pas : les flèches parcourent la liste, le choix ne vaut et le panneau ne se ferme qu'au bouton. *Annuler* et Échap
   ferment sans rien changer ; le focus entre dans le panneau à l'ouverture et revient au bouton qui l'a ouvert ;
   après un choix, ce bouton peut avoir disparu, et le focus va à la **ligne traitée** (`tabindex="-1"`). Le choix se modifie
   ensuite par *Choisir une autre facture*. Patron de
   `GapTreatmentPanel.svelte`, **sauf l'ordre de ses boutons** (#2281). Un choix vaut confirmation. **Tant que le choix manque**, la ligne ne montre que la phrase et le bouton : ni première facture, ni
   score, ni écart. Ils paraissent, pour la facture choisie, une fois le choix fait.
8. **AC-8 — `withChoice(proposal, invoiceId)`** met la facture choisie en tête : rendu, écart, frais, envoi et compte
   rendu suivent sans autre changement. Geste modifiable avant l'envoi. **Un choix ne s'efface jamais en silence**, première
   facture ou non. Au rechargement :
   - la clé (`treatmentKey` : transaction, facture, reste dû et frais) se calcule sur la facture **choisie** et se cherche parmi
     **toutes** les candidates de la ligne, non sur la première seule ;
   - les choix se réappliquent **avant** le tri des écarts traités, qui se lisent alors sur la facture choisie ;
   - si la facture choisie a changé ou n'est plus candidate, le choix tombe et **la ligne le dit**
     (`reconciliation-review-choice-lost`), même sans plus aucune candidate, jusqu'au geste suivant : une nouvelle réponse ou, si la
     ligne n'en demande plus, sa coche. Il en va de même d'une confirmation ;
   - une confirmation ne vaut pas choix : si `review` passe à `choose` pour la même facture, la ligne attend de nouveau.
9. **AC-9 — L'acceptation du serveur n'exige pas de preuve du geste** : elle exécute la facture nommée. Le guide de l'API
   dit de ne pas accepter `candidates[0]` quand `review` est posé, et ce que vaut `contactScore` (`0`, `0.5`, `1`), ⚠️.
   **Rôle Consultation** : sans objet. Le serveur lui refuse la liste des propositions et cela ne change pas (Guy, 2026-12-15 :
   un rôle ne voit pas ce qu'il ne peut faire). La case, les boutons et le panneau gardent la garde `canWrite` du reste de l'écran.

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
| `reconciliation-review-several-customers` | Le nom du payeur correspond à plusieurs clients. Choisissez la bonne facture. | Der Name des Zahlers passt zu mehreren Kunden. Wählen Sie die richtige Rechnung. | Il nome di chi ha pagato corrisponde a più clienti. Scegliete la fattura giusta. | The payer’s name matches several customers. Choose the right invoice. |
| `reconciliation-review-legend` | Choisissez la facture que ce paiement règle. | Wählen Sie die Rechnung, die mit dieser Zahlung beglichen wird. | Scegliete la fattura che questo pagamento salda. | Choose the invoice that this payment settles. |
| `reconciliation-review-choose` | Choisir la facture | Rechnung wählen | Scegliere la fattura | Choose the invoice |
| `reconciliation-review-other` | Choisir une autre facture | Andere Rechnung wählen | Scegliere un’altra fattura | Choose another invoice |
| `reconciliation-review-missing` | Des lignes cochées attendent votre choix ou votre confirmation : répondez, ou décochez-les, avant d’accepter. | Angekreuzte Zeilen warten auf Ihre Auswahl oder Bestätigung: Antworten Sie oder entfernen Sie das Häkchen, bevor Sie annehmen. | Alcune righe selezionate attendono una scelta o una conferma: rispondete o deselezionatele, prima di accettare. | Some checked lines are waiting for your choice or confirmation: answer, or uncheck them, before accepting. |
| `reconciliation-review-option` | { $client }, facture { $number } du { $date }, { $due } dû, échéance { $dueDate } | { $client }, Rechnung { $number } vom { $date }, { $due } geschuldet, fällig am { $dueDate } | { $client }, fattura { $number } del { $date }, { $due } dovuto, scadenza { $dueDate } | { $client }, invoice { $number } of { $date }, { $due } due, payable by { $dueDate } |
| `reconciliation-review-no-name` | non indiqué | nicht angegeben | non indicato | not given |
| `reconciliation-review-choice-lost` | La facture retenue pour ce paiement a changé : votre réponse n’est plus valable. Vérifiez la ligne. | Die für diese Zahlung gewählte Rechnung hat sich geändert: Ihre Antwort gilt nicht mehr. Prüfen Sie die Zeile. | La fattura scelta per questo pagamento è cambiata: la vostra risposta non è più valida. Verificate la riga. | The invoice chosen for this payment has changed: your answer is no longer valid. Check the line. |

`reconciliation-labels-priority-hint`, qui promet « une seule proposition » par transaction, gagne une phrase :
« Dans le doute, Kesh vous demande de choisir la facture ou de confirmer le client. » / « Im Zweifel bittet Kesh Sie, die
Rechnung zu wählen oder den Kunden zu bestätigen. » / « In caso di dubbio, Kesh vi chiede di scegliere la fattura o di
confermare il cliente. » / « When in doubt, Kesh asks you to choose the invoice or to confirm the customer. »

## Tests et mutations

- **`kesh-reconciliation`**, nom : `ordre_des_mots_indifferent` (note `1.0` affirmée) ;
  `mot_en_plus_ou_en_moins_douteux` (note `0.5` affirmée, dans les deux sens) ; `lettre_decomposee_equivalente` ;
  `muller_mueller_muller_equivalents` ;
  `contenance_en_mots_entiers_ferme`, `contenance_dans_un_mot_douteuse`, `memes_mots_fermes_malgre_la_contenance_dans_un_mot`,
  `nom_dans_un_mot_reste_propose` (D5) ; `un_seul_mot_commun_non_reconnu` (« Müller Marc », et « Muller » seul, pour « Anna Müller ») ; `mot_partiel_non_reconnu` (« Müller Annabelle » pour « Anna Müller ») ;
  `deux_mots_communs_sans_inclusion_non_reconnu` (« Rossi Jean Müller » pour « Anna Müller Rossi ») ;
  `noms_sans_mot_jamais_egaux` (« - » pour « ... ») ; `contact_d_un_seul_mot_jamais_douteux` (« Muller » pour « Müller » : ferme) ; `entreprise_forme_juridique_exigee`.
- **`kesh-api`**, unitaires de `row_review` : `nom_douteux_a_confirmer`, `nom_ferme_rien` (« Müller Anna » compris),
  `numero_ou_qrr_leve_le_doute`, `homonymes_choix`, `homonymes_fermes_choix`,
  `nom_contenu_dans_un_autre_choix` (« Martin », « Martin Dupont »), `autre_client_non_reconnu_rien`,
  `meme_contact_deux_factures_rien`,
  `homonyme_d_un_autre_montant_choix`.
- **`kesh-reconciliation`**, `nom_fournisseur_inchange`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `nom_douteux_accepte_apres_confirmation`,
  `nom_douteux_trop_paye_retient_la_regle`, `les_candidates_portent_echeance_numero_et_localite`.
- **Vitest** : `row-review.test.ts` (`awaitingGesture`, table des trois gestes ; `withChoice` ; **confirmation gardée, puis
  `review` devenu `choose` : la ligne attend** ; **choix d'une facture non première gardé, et l'écart traité sur elle** ; choix
  perdu),
  `ReconciliationProposals.test.ts` (deux noms ; *Accepter* grisé, **sa raison visible et reliée**, puis actif ; lot mixte ;
  **un clic sur un bouton radio laisse le panneau ouvert ; Échap et *Annuler* ne changent rien et rendent le focus au bouton
  d'ouverture ; focus à la ligne après un choix ; *Choisir la facture* grisé sans coche, sa phrase visible et reliée** ; **avant le choix, ni facture, ni score, ni écart** ; geste gardé après rechargement ; tombé si le reste dû a changé, **avec la
  phrase qui le dit**, qu'il reste ou non une candidate). **Playwright** :
  `reconciliation-payer-name.spec.ts`, dont le **parcours au clavier** (`page.keyboard`) : deux flèches, panneau toujours ouvert,
  troisième facture choisie au bouton. Il ne se prouve pas en Vitest : jsdom ne fait pas cocher un bouton radio par une flèche.
- Aucun test de concurrence : les règles sont pures, l'acceptation garde ses verrous.

| Mutation | Test qui rougit |
|---|---|
| M1 : un seul mot commun suffit | `un_seul_mot_commun_non_reconnu` |
| M2 : nom ferme malgré un mot en plus | `mot_en_plus_ou_en_moins_douteux` |
| M3 : doute gardé malgré le numéro | `numero_ou_qrr_leve_le_doute` |
| M4 : homonymes jugés sur le seul nom douteux | `homonymes_fermes_choix` |
| M5 : `onAccept` sans `awaitingGesture` | `ReconciliationProposals.test.ts`, lot mixte |
| M6 : règle du nom étendue aux fournisseurs | `nom_fournisseur_inchange` |
| M7 : mêmes mots exigés pour le choix | `nom_contenu_dans_un_autre_choix` |
| M8 : première facture affichée avant le choix | `ReconciliationProposals.test.ts`, avant le choix |
| M9 : geste gardé malgré un reste dû changé | `ReconciliationProposals.test.ts`, après rechargement |
| M10 : clé cherchée sur la première candidate seule | `row-review.test.ts`, choix d'une facture non première |
| M11 : mêmes mots tenus pour douteux | `ordre_des_mots_indifferent` |
| M12 : choix tombé sans le dire | `ReconciliationProposals.test.ts`, phrase du choix tombé |
| M14 : réponse tombée tue sans candidate ; phrase que la coche ne lève pas, ou lève trop tôt | `ReconciliationProposals.test.ts`, deux cas de la phrase |
| M15 : nom du payeur découpé à chaque candidate | `noms_decoupes_une_fois` |
| M16 : retour à la contenance de texte, ferme dans un mot (D5) | `contenance_dans_un_mot_douteuse`, `nom_dans_un_mot_reste_propose` |
| M17 : ligne sans numéro de client ni localité ; case non reliée à la phrase tombée | `ReconciliationProposals.test.ts`, deux cas |
| M18 : accent décomposé tenu pour une fin de mot | `contenance_dans_un_mot_douteuse` |
| M19 : écarts traités triés avant de réappliquer les choix | `ReconciliationProposals.test.ts`, écart traité sur une facture choisie |
| M13 : panneau fermé dès la coche | `reconciliation-payer-name.spec.ts`, au clavier ; `ReconciliationProposals.test.ts`, clic sur un bouton radio |

## Recette visuelle

Données inventées, hors du dépôt : nom douteux avant et après confirmation ; autre facture choisie ; homonymes,
avant et après le choix ; panneau d'une liste de cinquante factures ; choix tombé après rechargement ; lot mixte
avec *Accepter* grisé et sa raison.

## Tâches

- [x] **T0** — Relire la 116-5 livrée.
- [x] **T1** — Tests rouges ; commit.
- [x] **T2** — Retrait des accents partagé, `name_words` et la note de contact ; commit.
- [x] **T3** — `row_review`, champs des candidates, guide de l'API ; commit.
- [x] **T4** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [x] **T5 — Manuel** (`.tex` seulement). Tous les passages de la liste close ci-dessous. Règles visibles : **la règle du nom, texte ci-dessous,
  écrit une seule fois**, au critère « Contact » ; les autres passages y renvoient ; la confirmation revient à chaque paiement tant que la fiche du client n'écrit pas le nom comme la banque :
  complétez-la (ce nom s'imprime sur la facture), ou demandez au client d'indiquer le numéro de la facture, qui suffit ;
  ce que la ligne demande alors ; un nom qui correspond à plusieurs clients oblige à
  choisir, même si un seul des montants est exact ; le numéro complet ou la référence QR lève le doute ; une ligne
  en attente ne part pas dans un lot ; le geste tient tant que la facture ne change pas, et la
  ligne dit quand il ne vaut plus ; pour une entreprise, la forme juridique compte : écrivez-la
  comme la banque ;
  les factures fournisseur ne sont pas concernées.
- [x] **T6** — Mutations, recette visuelle.
- [x] **T7** — Gate complet, E2E complet, Dev Agent Record, push de la branche `story/…`.

### Texte du manuel : la règle du nom

Seul énoncé pour l'utilisateur, accordé à l'AC-2 ; il se met en forme au `.tex` sans changer de sens.

> Kesh compare le nom du payeur, tel que la banque l'écrit, à celui du client, sans tenir compte des majuscules.
>
> - Si l'un des deux noms contient l'autre tel quel, accents compris et en mots entiers, le client est reconnu : « Peter Muster »
>   dans « Herr Peter Muster ».
> - Sinon, Kesh compare les mots, sans tenir compte de leur ordre ni des accents ; un « e » placé juste après un « a », un « o » ou
>   un « u » ne compte pas, et « ß » vaut « ss ». Ainsi « ü », « ue » et « u » se valent, de même « ä », « ae » et « a », ou « ö », « oe »
>   et « o » ; « Michael » et « Michal » sont donc le même mot. Si les deux noms ont exactement les mêmes mots, le client est reconnu : « Müller Anna » pour « Anna Müller ».
> - Si tous les mots du nom le plus court se retrouvent, en mots entiers, dans l'autre, et qu'il en compte au moins deux, le nom
>   est douteux : Kesh montre les deux noms et vous demande de confirmer. Ainsi « Muller Anna » pour « Anna Maria Müller ».
> - Le nom est douteux aussi si l'un des deux contient l'autre tel quel, mais à l'intérieur d'un mot : « Anna Rossi » dans « Joanna
>   Rossi », ou un nom que la banque a coupé au milieu d'un mot ou collé à un autre.
> - Dans les autres cas, le nom ne compte pas : « Muller » seul pour « Anna Müller ».
>
> Un nom court est reconnu dans tout nom qui le contient en mots entiers : « Martin » dans « Martin Dupont ».
> Écrivez donc le prénom et le nom du client, et vérifiez le nom affiché avant d'accepter.

### Liste close des passages (relevée le 2026-12-26, à refaire au T0)

`grep`, sans tenir compte de la casse, de « nom du client », « nom de son client », « nom de la contrepartie », « contrepartie »,
« la première », `contactScore` et `candidates[0]`, sur les `.tex` des deux manuels, le guide de l'API, `website/` et
`README.md` ; à refaire aussi sur les PDF aplatis.

| Document | Passage | À écrire |
|---|---|---|
| `reconciliation-bancaire.tex`, § des trois critères | « Contact » : « le nom de la contrepartie contient celui du client […], ou l'inverse » | **le texte ci-dessus, une fois** ; les autres y renvoient |
| idem, § « À score égal » | « Kesh applique la règle d'imputation de la loi » | sauf entre deux clients reconnus : Kesh demande |
| idem | « Entre deux clients que rien ne distingue, cet ordre n'est qu'un choix par défaut » | reste vrai si aucun nom n'est reconnu |
| idem, § de la liste | « la candidate affichée est la première que propose Kesh » | sauf quand un choix est attendu ; section neuve pour la ligne en attente |
| `faq-et-depannage-utilisateur.tex` | « Le score de la facture est nul » | le nom n'est pas reconnu : renvoi à la règle |
| `docs/api-external.md`, acceptation d'une proposition | « L'écran affiche et accepte `candidates[0]` » | sauf quand `review` est posé |
| idem | `contactScore > 0` : « contrepartie liée au nom du client » | `0.5` : nom douteux ; ⚠️ |

**Relus, rien à changer** : les passages qui disent une facture « désignée par la référence du paiement ou le nom de son
client » ; les règles d'affectation, dont *Contrepartie contient* ; la notation des factures fournisseur au guide. Le site et
`README.md` n'en disent rien.

## Dev Notes

- **Transactions en attente** : le nom est déjà en base ; elles sont notées à neuf à chaque affichage. Aucun rapprochement
  passé ne bouge.
- **Angles morts assumés** : la contenance en mots entiers reste ferme, « Martin » est donc reconnu dans « Martin Dupont », sans
  question s'il est le seul client reconnu parmi les candidates ; un « e » qui suit un « a », un « o » ou un « u » ne compte
  pas (« ae », « oe », « ue » valent « a », « o », « u »), et « ß » vaut « ss » : Bauer et Baur, Michael et Michal, Joel et Jol se
  confondent donc, et Kesh demande de choisir si les deux ont une facture candidate ;
  initiales et diminutifs ne sont pas reconnus ;
  entre factures ordinaires, un fragment de numéro (0,20) passe encore devant un nom ferme (0,10), sans question ; un homonyme **sans** facture candidate ne se
  signale pas, ni celui dont la facture vient au-delà des cinquante candidates que la requête retient (`LIMIT 50`) ; des mots en plus peuvent venir d'un autre membre de la famille, d'où la confirmation ;
  les lettres `ø`, `đ`, `ł` et `ı` ne se ramènent pas à `o`, `d`, `l` et `i`, et « S.A. » ne vaut pas « SA » : ces noms, écrits dans
  un autre ordre, ne sont pas reconnus, comme aujourd'hui ;
  un nom que la banque coupe au milieu d'un mot demande une confirmation à chaque paiement (D5) ; collé sans espace, un nom de
  deux mots (« DUPONTMARTIN » pour « Martin Dupont ») n'est pas reconnu, comme avant, et la facture reste proposée par son
  montant ;
  un nom dont les accents sont écrits à part (forme décomposée), dans la banque ou la fiche seulement, ne se reconnaît pas par
  contenance, comme avant : « Müller » ainsi écrit seul pour « Anna Müller » ne compte pas ; de même, deux homonymes dont l'un est
  écrit ainsi, ou avec une espace double, ne montrent ni numéro de client ni localité ;
  un nom réduit à un signe (« - ») est contenu dans tout nom qui porte ce signe, « Jean-Pierre Dupont » par exemple, et vaut `1.0` :
  un signe n'est pas l'intérieur d'un mot, et D5 ne change pas ce cas.
- **#76** (KF-026, une seule candidate à l'écran) : la liste y répond pour les factures client, dans le doute seulement ; l'issue
  reste ouverte.
- **Un effet à connaître** : une facture au montant exact demande une confirmation si le nom est douteux, et n'en
  demande pas si le nom est tout autre, comme aujourd'hui ; un loyer y fait exception, s'il est disputé
  ou échu depuis plus de 30 jours (116-2b).
- **Sauvegarde, export, audit** : rien ne change ; les notes enregistrées à l'audit suivent la nouvelle règle.
- **Périmètre exclu** : mémoire du payeur (**un appariement automatique propose, il ne crée jamais**) ; personnes du bail
  (Q6) ; factures fournisseur.

## Questions au Project Lead (numéros de l'epic)

Aucune qui bloque. O1 est un choix de l'orchestrateur, dit au Project Lead. **Q6** (cotitulaire ou conjoint reconnu) reste ouverte, pour l'Epic 117.

## Notes de version

- ⚠️ API : dans une proposition de rapprochement, `contactScore` d'une facture client peut valoir `0.5`, pour un nom douteux ; il
  ne valait que `0` ou `1`. Un client qui accepte `candidates[0]` ne doit pas le faire quand `review` est posé.
- Le rapprochement reconnaît aussi le nom du payeur écrit dans un autre ordre ou sans accents ; un nom voisin peut demander une
  confirmation. Le manuel donne la règle.
- Un numéro de facture collé à un mot par un point (« Nr.F-2026-0012 », « F-2026-0012.Merci ») est reconnu.
- ⚠️ Un nom qui n'est contenu qu'à l'intérieur d'un mot (« Anna Rossi » dans « Joanna Rossi ») n'est plus reconnu d'office : Kesh
  demande de confirmer le client. Les factures fournisseur ne changent pas.
- Si le nom du payeur correspond à plusieurs clients, Kesh demande de choisir la facture.
- API : `review` dans une proposition de rapprochement ; `dueDate`,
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
- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p2.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 4,
  prémisses relues au code, tous corrigés : phrase du haut de page (L1) ; ⚠️ sur `contactScore` (L2) ; choix d'une facture non
  première gardé, et jamais effacé en silence, M10 et M12 (L3) ; liste dans le panneau de la ligne, que
  le rôle Consultation n'ouvre donc plus (L4). **Contenu neuf** :
  Q-1 du rapport, un nom aux mêmes mots devient **ferme** (O1, choix de l'orchestrateur) ; un mot en moins, non reconnu
  jusqu'ici, devient douteux ; M1 et M2 récrites, M11 neuve. Q-4 : le montant n'entre pas dans `several_customers`, c'est
  voulu. Section « Écarts laissés » ajoutée. Après la passe : 10 critères, 8 tâches (T0 à T7), 12 mutations.
- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p3.md`). CRITICAL 0, HIGH 0, MEDIUM 2, LOW 6,
  prémisses relues au code, tous corrigés. **MEDIUM** : M1, la règle du nom s'énonce partout en deux temps, la contenance
  d'abord ; M2, geste explicite, *Annuler* puis *Choisir la facture*, clavier, Échap et retour du focus, M13. **LOW** : lettres et
  formes non reconnues, nom sans mot (L1) ; Consultation (L2) ; comment faire cesser la question (L3) ; tests, une confirmation ne
  vaut pas choix (L4) ; liste close des passages (L5) ; genre du panneau dans l'état (L6). **Signal de recyclage déclaré au
  Project Lead** : de 0 MEDIUM à la passe 2 à 2 MEDIUM ; M2 naît du correctif L4 de la passe 2, M1 du contenu neuf O1. Pas de
  découpage : la variante simple, un geste explicite au lieu d'une fermeture automatique, est retenue. Après la passe : 10 critères, 8 tâches (T0 à T7), 13 mutations.
- 2026-12-26 — **Validation, passe 4** (ciblée sur `e1010516d` et `1d9cd7ae0`, contexte frais, Sonnet ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-6-2b-p4-ciblee.md`). CRITICAL 0, HIGH 0, MEDIUM 3, LOW 2, prémisses
  relues au code, tous corrigés. **MEDIUM** : M1, la borne des deux mots communs manquait à cinq résumés de la règle ; **la cause
  est supprimée** : la règle ne s'énonce plus en entier qu'à l'AC-2, et au texte du manuel pour l'utilisateur, tous deux relus
  contre `matching.rs` et les cas de test ; O1, les notes de version et l'epic la résument et renvoient. M2, phrase visible en
  tête de la liste, légende et raison du bouton grisé. M3, parcours au clavier et M13 à Playwright. **LOW** : noms sans mot,
  contenance laissée telle quelle (L1) ; focus à la ligne, facture cochée seulement si un choix existe (L2). **Recyclage déclaré
  de nouveau** : M1 revient pour la troisième fois sur le même énoncé ; M2 et M3 naissent du correctif M2 de la passe 3. Après la
  passe : 10 critères, 8 tâches (T0 à T7), 13 mutations.
- 2026-12-26 — **Validation, passe 5** (ciblée sur `354d798ca`, contexte frais, Haiku ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-6-p5-ciblee.md`, consigné d'après la relecture de l'orchestrateur). CRITICAL 0, HIGH 0,
  MEDIUM 2, LOW 5. **Deux MEDIUM reclassés LOW par l'orchestrateur** : le nom coupé par la banque, phrase vraie quand la coupure
  tombe dans un mot, ambiguë entre deux mots, supprimée avec sa jumelle des Dev Notes, la règle complète suffisant ; les notes de
  version, qui résument sans promettre de borne, raccourcies, comme O1 et l'epic. **LOW** : « en mots entiers » au manuel ;
  raison d'*Accepter* grisé, reliée et affirmée par un test ; phrase aux écarts ; M13 rougit aussi en Vitest. Contrôlé par `grep`,
  AC-2, texte du manuel et quatre langues relus ensemble.
- 2026-12-26 — **Validation terminée, cinq passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/2/8 (Opus 5.6), 0/0/0/4 (Fable
  5.2), 0/0/2/6 (Opus 5.6), 0/0/3/2 (Sonnet, ciblée), 0/0/2/5 (Haiku, ciblée), soit 0/0/0/7 après les deux reclassements.
  Recyclages déclarés aux passes 3 et 4. 10 critères, 8 tâches (T0 à T7), 13 mutations.

- 2026-12-26 — **Développement terminé** (Opus 5.6), statut `review`. 13 mutations tuées. Prémisse fausse relevée : le serveur refuse la
  liste au rôle Consultation (AC-9, T5) ; le manuel ne le promet pas. Écart : nom du client affiché sur la ligne. Reste T7.
- 2026-12-26 — **Revue de code, passe 1** (complète, contexte frais, Sonnet 5.6, sur `ae044bd6b` ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-6-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 5, tous corrigés. **MEDIUM** : M1, la règle du « e » omis
  et de « ß » écrite au manuel, au guide et aux angles morts. **LOW** : réponse tombée dite aussi sans candidate, et levée par la
  coche quand la ligne n'en demande plus, M14 (L1) ; condition de la question au manuel (L2) ; `LIMIT 50` aux angles morts (L3) ; test
  de charge remplacé par un compte des découpages, M15 (L4) ; captures à reprendre au serveur réel, faites avec D5 (L5). Rôle
  Consultation : AC-9 et T5 corrigées, test et capture retirés. Contrôles ciblés verts : nextest 2183/2183, Vitest 11 151/11 151,
  E2E ciblé 55/55.
- 2026-12-26 — **CONTENU NEUF, BOUCLE NEUVE DE REVUE** (décision du Project Lead du 26 décembre au soir, D5) : un nom contenu
  seulement à l'intérieur d'un mot de l'autre devient douteux. AC-2 (points 2 et 5), D2 annotée, texte du manuel, angles morts, notes
  de version, tests et M16. La boucle de revue précédente s'arrête à sa passe 1 ; la première passe de la boucle neuve est complète.
- 2026-12-27 — **Boucle neuve, passe 1** (complète, contexte frais, Opus 5.6, sur `8dbace3cd` ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-6-bn-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 5, tous corrigés en un lot : la ligne dit quel
  homonyme est retenu, par la même fonction que la liste (L1) ; « reconnu ou douteux » au manuel (L2) ; accent décomposé (L3) ; case de
  la ligne reliée à la phrase tombée (L4) ; textes périmés, dont la 116-2a (L5). **Joint au lot** : la règle du point de la 116-5
  (son AC-1). Tendance, de la revue de code P1 à celle-ci : 0/0/1/5, puis 0/0/0/5. Suite : une passe ciblée sur ce lot.
- 2026-12-27 — **Boucle neuve, passe 2** (complète, contexte frais, Sonnet 5.6, sur `b833087d3` ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-6-neuve-p2.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2, traités sans code de production : test de
  l'écart traité sur une facture choisie, gardé au rechargement, M19 (L1) ; accents décomposés aux angles morts (L2). **Revue de code
  terminée.** Tendance (CRITICAL/HIGH/MEDIUM/LOW) : boucle avant D5, 0/0/1/5 (Sonnet 5.6) ; boucle neuve, 0/0/0/5 (Opus 5.6), puis
  0/0/0/2 (Sonnet 5.6). Aucun reclassement.
- 2026-12-27 — **clôture** : gate complet et E2E complet verts, communs à la réunion des loyers : `gate-ci.sh` 10 364 passés, 0 échec, 43 ignorés sur `c9837f7df` ; E2E 926 passés, 28 ignorés, 7 échecs, tous de la KF-029, sur `7e04451b4` (la fiche de la 80-5b seule les sépare).

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6 (`claude-opus-5-6`).

### Debug Log References

- **T0**, étape 0 : 116-5 livrée relue (`PaymentTexts`, `propose_matches`, `order_candidates`, garde des règles, écran, panneau
  d'écart) ; les prémisses de la fiche tiennent. Liste close du manuel refaite : même liste.
- **T1**, rouge prouvé avant le code : 219 tests Rust lancés, 14 rouges, tous de cette story ; en Vitest, `row-review.test.ts`
  (module absent) et le bloc 116-6 de `ReconciliationProposals.test.ts`.
- **Mutations** M1 à M13 : toutes tuées par le test prévu, binaires et sources restaurés, puis tout au vert. M13 est prouvée en
  Vitest ; elle n'a pas été rejouée sous Playwright.
- **Gate ciblé final** (sur l'arbre livré) : `fmt`, `clippy --workspace`, nextest 2183/2183 (kesh-core, kesh-reconciliation, kesh-i18n,
  binaires `*reconciliation*` et des prestataires, `provider_env`, `textes_coherents`, `services_motif`, `services_rollout`) ;
  frontend `check`, `lint-i18n-ownership`, Vitest 11 150/11 150, `build` ; E2E ciblé, 55 tests de rapprochement et de rôle.
  **Gate complet et E2E complet non lancés** : T7, à l'orchestrateur.

### Completion Notes List

- Le nom se compare d'abord par contenance, puis par mots, pour les seules factures client ; `kesh-core::text::strip_accents` sert
  aussi à `account_label_key`. Le nom du payeur et ses mots se préparent une fois par transaction (`PaymentTexts`) ; `noms_decoupes_une_fois`
  compte ces découpages au lieu de mesurer un temps.
- L'écran garde la liste servie et en dérive la liste affichée : la facture choisie passe en tête, et le rendu, l'écart, l'envoi et
  le compte rendu suivent. `awaitingGesture` commande seul *Accepter*, la phrase et la garde d'`onAccept` ; le geste sur la facture
  passe avant l'écart, qui attend ensuite.
- **Le rôle Consultation** (AC-9, T5) : prémisse fausse de la fiche, tranchée à la revue P1. Le serveur refuse
  `GET /reconciliation/proposals` à ce rôle, et ses droits ne changent pas : l'AC-9 et la T5 sont corrigées, le test Vitest et la
  capture de cet état inatteignable retirés, les gardes `canWrite` gardées.
- **Écart** : la ligne d'une facture client porte maintenant le **nom du client**, comme celle d'un fournisseur. Le texte du manuel dit
  de « vérifier le nom affiché », et rien ne l'affichait. L'espace perdue après le tiret est rétablie aux deux lignes.
- Un serveur antérieur n'envoie ni `review` ni les quatre champs : ils sont facultatifs côté écran.
- **D5** : la contenance en mots entiers se lit sur le texte, sans découper le nom ; le découpage ne sert qu'à défaut, une fois par nom.
  Une facture fournisseur garde la contenance de texte. Rouge prouvé (2 tests sur 162), puis vert ; M1, M2, M6, M11, M15 et M16 tuées.
- **Contrôles ciblés après D5** : fmt, clippy, nextest 2186/2186, Vitest 11 151/11 151, `check`, lint i18n, `build`. E2E ciblé :
  54 sur 55 ; `reconciliation-group.spec.ts` (« compte désigné inutilisable ») a dépassé son délai de 30 s, puis est passé deux fois
  de suite (22/22). Gate complet et E2E complet non lancés : T7.
- **Boucle neuve, remédiation de la passe 1** : rouge prouvé (2 tests Rust, 2 Vitest), puis vert ; M17, M18 et M10 de la 116-5 tuées.
  Contrôles ciblés : fmt, clippy, nextest 2187/2187, Vitest 11 153/11 153 (garde des libellés relevée à 266 pour `clientLabel`),
  `check`, lint i18n, `build`, E2E ciblé 55/55. Gate complet et E2E complet non lancés : T7.
- Recette visuelle : neuf captures du serveur réel sur une base jetable, hors dépôt (`s116-6/recette/`).

### File List

- `crates/kesh-core/src/text.rs`
- `crates/kesh-reconciliation/src/matching.rs`
- `crates/kesh-api/src/provider_env.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`, `reconciliation_vat.rs`
- `crates/kesh-api/tests/reconciliation_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/reconciliation/` : `row-review.ts` et son test, `InvoiceChoicePanel.svelte` (nouveaux) ;
  `ReconciliationProposals.svelte` et son test, `proposal-gap.ts`, `reconciliation.types.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/reconciliation-payer-name.spec.ts` (nouveau)
- `docs/api-external.md`
- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`, `faq-et-depannage-utilisateur.tex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- 2026-12-27 : gate-ci sur `c6e9d2b4a` 8 091 / 1 / 22, arrêté à la garde `lexique_sondes` (kesh-db) : deux items de test hors liste (`mod row_review_tests`, et un `#[cfg(test)]` posé sur une instruction de `name_words`). L'appel passe par `count_name_words_call`, vide hors des tests ; la liste est complétée. `lexique_sondes` 4/4, `kesh-reconciliation` 163/163, clippy des deux crates. Gate complet à rejouer, commun avec l'epic 80.
- 2026-12-27 : fronte2e complet sur `c6e9d2b4a` : 906 passés, 28 sautés, 7 échecs, exactement ceux de la KF-029. La suite du serveur se rejoue avec le lot des loyers (`story/80-lot-loyers`).
