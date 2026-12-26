# Story 116-2b : plusieurs loyers possibles, choix obligatoire

Status: draft (fiche rédigée ; validation à ouvrir)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources :
`epic-116-reglement-loyers.md`, la section « Epic 116 » de l'epic 80, la fiche 116-2a, le code relu à cette tête. Née de
la coupe de la 116-2.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire). Branche : `story/116-2b-loyers-ambigus`.
**Aucune migration.** Dépend de : 116-1, 116-2a. Bloque : rien.

## Ce qui est déjà décidé

- **D1** — Plusieurs loyers ouverts du même montant, payeur non reconnu : Kesh le signale, montre le locataire et la
  période de chacun, **n'en met aucun en avant**.
- **D2** — *Accepter* reste grisé jusqu'au choix.
- **D3** — L'ordre d'imputation reste pour les factures ordinaires et pour les loyers d'un locataire reconnu.

## Story

En tant que bailleur,
je veux choisir moi-même le loyer quand Kesh ne reconnaît pas le payeur et que plusieurs loyers conviennent,
afin que le premier paiement d'un nouveau locataire ne solde pas la dette de l'ancien.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

- Le serveur rend **toutes** les candidates (`ReconciliationProposal.candidates`) ; `order_candidates` les trie par rang,
  note, puis ordre d'imputation.
- L'écran ne lit que `candidates[0]` (`ReconciliationProposals.svelte` : `acceptableCandidate`, `onAccept`, rendu de la
  ligne), et le dit au-dessus de la liste (`reconciliation-labels-priority-hint`).
- *Accepter* se grise déjà pour une ligne sans candidate ou à l'écart non traité (`selectionHasUnmatched`,
  `selectionUntreatedGaps`) ; ce mécanisme s'étend.
- `POST /reconciliation/accept` reçoit déjà l'identifiant de la facture choisie, et juge toute candidate, pas seulement la
  première.
- `bears_identity_hint` compte la note de référence `0.5` (quatre caractères communs) comme un indice. Elle ne désigne
  personne.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`.

## Critères d'acceptation

### Serveur

1. **AC-1 — Champ additif `choice`** sur la proposition : `null`, ou `{ reason: "several_rents", invoiceIds: [...] }`.
   Une fonction pure, `rent_choice(candidates)`, en est la seule définition. Elle rend un choix quand :
   - la première candidate est une facture client au montant exact, sans **identité forte** (note de référence et de
     contact toutes deux inférieures à `1.0`) ;
   - au moins **deux** candidates au montant exact et sans identité forte sont des loyers (`leaseKind = "rent"`).
2. **AC-2 — Ce que contient le choix** : toutes les factures client au montant exact et sans identité forte, factures
   ordinaires comprises, triées par nom de client, puis période ou date, puis identifiant. Jamais par ordre d'imputation,
   qui en mettrait une en avant.
3. **AC-3 — Hors de ce cas, rien ne change** : locataire reconnu, une seule facture de loyer, factures ordinaires
   seulement. L'ordre des `candidates` reste celui d'aujourd'hui.
4. **AC-4 — L'acceptation ne change pas.** Le serveur ne sait pas si l'appelant a choisi : il exécute la facture nommée.
   Le guide de l'API dit de ne pas accepter `candidates[0]` quand `choice` est posé.

### Écran

5. **AC-5 — La ligne à choix** : une phrase, puis un bouton radio par facture (client, période ou date, montant dû,
   échéance). Aucun n'est coché, aucun n'est mis en évidence, aucune note n'est affichée. Utilisable au clavier, avec
   légende de groupe.
6. **AC-6 — *Accepter* grisé** tant qu'une ligne sélectionnée attend son choix, avec la raison écrite ; l'acceptation d'une
   seule ligne aussi. Les autres lignes restent acceptables sans elle.
7. **AC-7 — Après le choix**, la facture choisie prend la place de la première candidate par une fonction unique,
   `withChoice(proposal, invoiceId)` : rendu, frais de rappel, envoi et compte rendu suivent sans autre changement. Le
   choix se modifie avant l'envoi. Il ne survit pas au rechargement de la page ; il tombe si la facture n'est plus
   candidate.
8. **AC-8 — *Rejeter*, *Régler des factures…* et le rapprochement manuel** restent offerts sans choix.
9. **AC-9 — La phrase du haut de page** dit l'exception.

### Selon la réponse du Project Lead

10. **AC-10 (Q1)** — Si la réponse est oui : le choix se pose aussi, avec la raison `rent_partial_or_exact`, quand la
    première candidate est au seul montant et qu'un loyer payé en moins (116-2a) porte une identité forte. Le choix
    contient ces deux sortes. Sinon, le montant exact reste en tête et le manuel le dit.
11. **AC-11 (Q2)** — Si la réponse est oui : pas de choix quand tous les loyers de la liste sont du **même bail** et
    qu'aucune facture ordinaire n'y figure. Il faut alors `leaseId` sur les candidates. Sinon, le choix se pose aussi.

## Le cas d'usage, pas à pas

L'ancien locataire doit le loyer de mars, 1500 francs. Le nouveau entre le 1er avril, au même loyer ; la facture d'avril
est validée. Le 28 mars arrivent 1500 francs, sous un nom inconnu, sans référence. Kesh montre les deux loyers, avec leurs
locataires et leurs périodes, et attend. Le bailleur choisit avril : mars reste dû par l'ancien.

Si la facture d'avril **n'est pas encore validée**, mars est seul candidat : aucun choix à poser. La ligne montre le nom
de l'ancien locataire (116-2a), et le manuel dit de valider les loyers avant de rapprocher.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-rent-choice` | Plusieurs factures correspondent à ce montant et le payeur n’est pas reconnu. Choisissez la bonne. | Mehrere Rechnungen passen zu diesem Betrag und der Zahler wurde nicht erkannt. Wählen Sie die richtige. | Più fatture corrispondono a questo importo e chi ha pagato non è riconosciuto. Scegliere quella giusta. | Several invoices match this amount and the payer is not recognised. Choose the right one. |
| `reconciliation-rent-choice-missing` | Choisissez d’abord la facture de chaque ligne qui en propose plusieurs. | Wählen Sie zuerst bei jeder Zeile mit mehreren Vorschlägen die Rechnung. | Scegliere prima la fattura di ogni riga che ne propone più di una. | First choose the invoice on each line that offers several. |
| `reconciliation-rent-choice-option` | { $client }, { $period }, { $due } dû, échéance { $dueDate } | { $client }, { $period }, { $due } geschuldet, fällig am { $dueDate } | { $client }, { $period }, { $due } dovuto, scadenza { $dueDate } | { $client }, { $period }, { $due } due, payable by { $dueDate } |

`reconciliation-labels-priority-hint` gagne une phrase dans les quatre langues : « Quand plusieurs loyers conviennent et
que le payeur n’est pas reconnu, Kesh vous demande de choisir. »

## Tests et mutations

- **`kesh-api`**, tests unitaires de `rent_choice` : `deux_loyers_payeur_inconnu`, `locataire_reconnu_pas_de_choix`,
  `un_loyer_et_une_facture_ordinaire_pas_de_choix`, `deux_loyers_et_une_facture_ordinaire_tous_presents`,
  `prefixe_commun_n_est_pas_une_identite`, `factures_ordinaires_seules_pas_de_choix`, `ordre_par_nom`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `ancien_et_nouveau_locataire` (le cas d'usage : choix posé, avril
  accepté, mars intact) ; `avril_non_valide_mars_seul_candidat`.
- **Concurrence** : `deux_utilisateurs_choisissent_le_meme_loyer` — deux transactions, le second envoi est refusé dans
  `failed[]`, rien n'est écrit deux fois.
- **Vitest** : `rent-choice.test.ts` (`withChoice`, choix perdu), `ReconciliationProposals.test.ts` (rien de coché,
  *Accepter* grisé puis actif, lot mixte).
- **Playwright** : `reconciliation-rent-choice.spec.ts` — le cas d'usage en entier.

| Mutation | Test qui rougit |
|---|---|
| M1 : seuil à un loyer | `un_loyer_et_une_facture_ordinaire_pas_de_choix` |
| M2 : `bears_identity_hint` au lieu de l'identité forte | `prefixe_commun_n_est_pas_une_identite` |
| M3 : première option cochée d'office | `ReconciliationProposals.test.ts`, rien de coché |
| M4 : tri par ordre d'imputation | `ordre_par_nom` |
| M5 : envoi de `candidates[0]` malgré le choix | `reconciliation-rent-choice.spec.ts` |

## Recette visuelle

Données inventées, hors du dépôt : ligne à choix, rien de coché, *Accepter* grisé avec sa raison ; ligne après le choix ;
trois options dont une facture ordinaire ; lot mixte.

## Tâches

- [ ] **T0** — Relire la 116-2a livrée ; réponses à Q1 et Q2.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — `rent_choice`, réponse, guide de l'API ; commit.
- [ ] **T3** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [ ] **T4 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex`, à la suite du § « À score égal, la facture échue
  la première » : la règle, puis le cas d'usage ; la phrase sur la candidate affichée. Règles visibles : quand Kesh
  demande de choisir ; ce que la liste contient ; *Accepter* grisé ; un locataire reconnu garde l'ordre d'imputation ; un
  loyer seul face à une facture ordinaire aussi ; valider les loyers du mois avant de rapprocher ; le choix se perd au
  rechargement ; comment corriger une erreur (annuler le rapprochement).
- [ ] **T5** — Mutations, recette visuelle.
- [ ] **T6** — Gate complet, E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Angles morts assumés** : deux homonymes sont tous deux « reconnus », l'ordre d'imputation tranche ; un nom court
  contenu par hasard dans celui du payeur vaut identité ; un cotitulaire ou un conjoint n'est pas reconnu, donc Kesh
  demande (Q6 de l'epic) ; au-delà de 50 factures au même montant, la liste est tronquée, et *Régler des factures…* les
  trouve toutes ; un client de l'API peut ignorer `choice`.
- **Sauvegarde, export, audit** : rien ne change.
- **Périmètre exclu** : mémoriser le payeur pour la fois suivante (**un appariement automatique propose, il ne crée
  jamais**) ; choix pour les factures ordinaires ; choix entre factures fournisseur.

### Écarts entre l'epic et le code

1. Le signal ne demande rien à `kesh-reconciliation` : les sous-scores suffisent.
2. La borne de 30 jours et la validation tardive font que le cas d'usage ne se présente pas toujours comme une
   ambiguïté : voir « Le cas d'usage ».

## Questions au Project Lead

- **Q1** — Un loyer payé en moins par un locataire **reconnu** passe derrière la facture d'un autre client au montant
  exact. Demander le choix ? **Recommandation : oui** (AC-10) ; sinon, le paiement d'un locataire nommé est proposé pour
  un autre.
- **Q2** — Loyers à égalité, tous du même bail, payeur non reconnu : dispenser du choix ? **Recommandation : oui**
  (AC-11), l'ordre d'imputation suffit ; la décision, à la lettre, le demande.
- **Q3** — Un seul loyer à égalité avec une facture ordinaire : laisser l'ordre d'imputation ? **Recommandation : oui**
  (AC-3).

## Notes de version

- Quand plusieurs loyers du même montant conviennent et que le payeur n'est pas reconnu, Kesh montre les locataires et les
  périodes et demande de choisir.
- API : champ `choice` dans les propositions de rapprochement.

## Change Log

- 2026-12-26 — Fiche rédigée, née de la coupe de la 116-2.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
