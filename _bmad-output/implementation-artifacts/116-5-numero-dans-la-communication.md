# Story 116-5 : numéro de facture dans la communication du virement

Status: done (2026-12-27)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources : décisions du Project Lead du
2026-12-26, `epic-116-reglement-loyers.md`, le code relu à cette tête. Les questions portent les numéros du fichier
d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire). Branche :
`story/116-5-numero-dans-la-communication`. **Aucune migration.** Dépend de : rien dans l'Epic 80. Bloque : 116-6,
116-2a et 116-2b, qui lisent la désignation d'une facture par son numéro.

## Ce qui est déjà décidé

- **D1** — Le rapprochement lit aussi la **communication libre** du virement. Il n'y reconnaît qu'un numéro de facture
  **complet**, bordé de séparateurs : ni préfixe, ni fragment.
- **D2** — Dans la **référence** aussi, un fragment ne vaut plus la note pleine ; seul le numéro complet y donne droit (Q10).
- **D3** — Tout cela vaut pour **toutes les factures client**, loyers ou non.

## Story

En tant qu'utilisateur,
je veux qu'un paiement dont la communication cite le numéro de ma facture lui soit rattaché,
afin que Kesh propose la bonne facture même sans référence QR.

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

### Le reste

- **Un seul point d'entrée** : proposition, garde des règles et acceptation appellent toutes `propose_matches`. La note de
  référence est propre à chaque sorte de facture (`MatchableDocument`).

## Écarts laissés (charte d'interface, § 14)

`ReconciliationProposals.svelte` n'est pas mis en entier sur la charte : ses écarts, relus au code le 2026-12-26, et leurs
issues sont au tableau de la fiche 116-2a (lignes de ce fichier et de `ScoreBadge.svelte`).

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-reconciliation`, `kesh-api` (un champ), `kesh-i18n` (un libellé), `frontend/…/reconciliation` (une ligne
d'affichage).

## Critères d'acceptation

### Le numéro

1. **AC-1 — Fonction pure `cites_number(text, number)`** dans `matching.rs`. Casse indifférente ; suites de blancs
   ramenées à une espace, des deux côtés. Vraie si `text` contient **au moins une**
   occurrence entière de `number` telle que, **avant comme après** :
   - le caractère voisin n'est ni une lettre ni un chiffre ;
   - si ce voisin est l'un de `- _ / #`, le caractère suivant dans la même direction n'est ni une lettre ni un chiffre ;
   - si ce voisin est un **point**, le caractère suivant n'est pas un **chiffre** *(modifié le 2026-12-27, livré avec la 116-6)*.

   « F-2026-1. », « Nr.F-2026-1 » et « F-2026-1.Merci » citent F-2026-1 ; « F-2026-12 », « F-2026-1/2 », « F-2026-1.2 » et
   « AF-2026-1 » non.
2. **AC-2 — Numéros cherchés dans un texte libre** : **au moins une lettre** et six lettres ou chiffres en tout.
   « 2026-12 » est aussi un mois, « 20260112 » une date, « F1 » peut être n'importe quoi. Cette condition ne vaut que pour les
   champs que Kesh ne lisait pas jusqu'ici, non pour la référence retenue (AC-9).
3. **AC-3 — Où l'on cherche** : `details`, et ceux de `reference`, `end_to_end_id` et `transaction_id` que `coalesce` laisse
   de côté, **chacun pour soi**. Un seul suffit pour la note `1.0`. Une référence sans rapport ne masque donc plus rien.
4. **AC-4 — La référence QR prime.** Si la référence retenue est une QRR valide, elle juge seule, comme aujourd'hui : la
   communication n'est pas lue, même si la QRR désigne une autre facture ou un autre créancier.
5. **AC-5 — Sinon, la meilleure note l'emporte** entre la référence retenue (AC-9) et le numéro cité (AC-3).
6. **AC-6 — Plusieurs numéros** dans un même texte : chaque facture citée reçoit la note pleine. Le montant départage,
   puis l'ordre d'imputation. Kesh ne somme rien.
7. **AC-7 — Garde des règles d'affectation** : une facture citée, que le paiement dépasse de 1 à
   5 centimes retient la règle, comme si la référence la désignait, à la proposition et à l'acceptation.
8. **AC-8 — Le reste ne bouge pas** : poids des notes, montant, fenêtre de dates. Le numéro
   n'élargit ni le montant ni les dates admis. Une facture que la recherche lisait déjà, mais qu'une note nulle écartait (1 à
   5 centimes au-dessus du paiement), apparaît désormais si elle est citée. Les **factures fournisseur** gardent leurs règles.
9. **AC-9 — Fin du fragment dans la référence.** Pour une facture client, la note `1.0` de la référence retenue exige une QRR
   de la facture, ou le numéro **complet et bordé** (AC-1), sans condition de lettre ni de longueur. Une simple contenance,
   dans un sens ou dans l'autre, et un début commun de quatre caractères valent `0.5`. « F-2026-12 » ne donne plus la note
   pleine à F-2026-1, ni « 2026 » à toutes les factures de l'année.

### Affichage

10. **AC-10 — La communication s'affiche** sur la ligne : champ additif `details` de `TransactionSummary`, texte brut
    échappé, coupé à deux lignes, le texte entier accessible au clavier. Rien si elle est vide.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-transaction-details` | Communication : { $text } | Mitteilung: { $text } | Comunicazione: { $text } | Message: { $text } |

## Tests et mutations

- **`kesh-reconciliation`**, numéro : `numero_complet_dans_la_communication` ; `numero_plus_long_non_reconnu` (F-2026-1 et
  F-2026-12, dans les deux sens) ; `ponctuation_de_fin_admise` ; `point_devant_une_lettre_ne_prolonge_pas` ; `suffixe_apres_barre_refuse` ;
  `numero_sans_lettre_non_cherche` ; `numero_court_non_cherche` ; `casse_et_blancs_indifferents` ;
  `texte_non_ascii_autour_du_numero` ; `reference_sans_rapport_ne_masque_plus` (`NOTPROVIDED`, référence bancaire) ;
  `qrr_d_une_autre_facture_prime` ; `deux_numeros_cites` (dont « F-2026-12 F-2026-1 »,
  qui cite les deux) ; `fournisseur_inchange` ; `fragment_dans_la_reference_demi_note`
  (les deux sens) ; `numero_complet_sans_lettre_dans_la_reference_note_pleine`. Les tests existants qui affirment la note
  pleine sur un fragment se reprennent, listés au Change Log ; les autres gardent leurs attentes.
- Le test de charge `propose_matches_handles_1000_x_500_under_200ms` reçoit une communication longue.
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `facture_citee_passe_devant_un_montant_egal` (proposition puis
  acceptation), `facture_citee_trop_payee_retient_la_regle`, `reference_bancaire_courte_ne_designe_plus`,
  `communication_dans_la_reponse` ; imports CAMT (`Ustrd` simple et multiple) et CSV avec et sans colonne de détails.
- **Vitest** : `ReconciliationProposals.test.ts` (communication affichée, vide, balises échappées). **Playwright** :
  `reconciliation-message-number.spec.ts`.
- Aucun test de concurrence : la règle est pure, l'acceptation garde ses verrous.

| Mutation | Test qui rougit |
|---|---|
| M1 : simple contenance dans la communication | `numero_plus_long_non_reconnu` |
| M2 : borne contrôlée d'un seul côté | `numero_plus_long_non_reconnu` (« AF-2026-1 ») |
| M3 : lettre obligatoire retirée | `numero_sans_lettre_non_cherche` |
| M4 : communication lue malgré une QRR | `qrr_d_une_autre_facture_prime` |
| M5 : `details` ajouté en fin de `coalesce` | `reference_sans_rapport_ne_masque_plus` |
| M6 : règles étendues aux fournisseurs | `fournisseur_inchange` |
| M7 : contenance encore à la note pleine | `fragment_dans_la_reference_demi_note` |
| M8 : lettre exigée dans la référence | `numero_complet_sans_lettre_dans_la_reference_note_pleine` |
| M9 : première occurrence seule examinée | `deux_numeros_cites` |
| M10 : point traité comme les autres séparateurs, ou jamais prolongeant | `point_devant_une_lettre_ne_prolonge_pas` |

## Recette visuelle

Données inventées, hors du dépôt : communication courte, longue, absente.

## Tâches

- [x] **T0** — Relire `matching.rs` sur la base de la story ; lister les tests existants que l'AC-9 change.
- [x] **T1** — Tests rouges ; commit.
- [x] **T2** — `cites_number` et la note de référence ; commentaire de `qr_unstructured_message` remis d'accord ; commit.
- [x] **T3** — Champ `details`, guide de l'API (liste close ci-dessous), écran, quatre langues, `sitesTotal` ; commit.
- [x] **T4 — Manuel** (`.tex` seulement). Tous les passages de la liste close ci-dessous. Règles visibles : **demandez à
  vos clients d'indiquer le numéro complet de la facture dans la communication** ; où Kesh le cherche ; un numéro
  incomplet ou collé à d'autres caractères n'est pas reconnu, séparer deux numéros par une espace ou une virgule ; un
  numéro sans lettre, ou de moins de six caractères, n'est lu que dans la référence ; la référence QR prime ; plusieurs numéros ; un
  relevé CSV sans colonne de détails n'apporte rien ; un morceau de numéro dans la référence ne vaut que la demi-note ; les
  factures fournisseur ne sont pas concernées ; le numéro n'élargit ni le montant ni les dates ;
  une facture citée mais **déjà réglée**, ou d'un autre montant, n'est pas proposée, et une autre du même montant peut l'être
  (un ordre permanent garde un vieux numéro) : comparez la communication affichée.
- [x] **T5** — Mutations, recette visuelle.
- [ ] **T6** — Gate complet, E2E complet, Dev Agent Record, push de la branche `story/…`.

### Liste close des passages (relevée le 2026-12-26, à refaire au T0)

`grep`, sans tenir compte de la casse, de « quatre caract », « contient le num », « le numéro contenu », « demi-score »,
« à moitié », « début commun », « communication », « numéro d'une facture », « désigne » et `referenceScore`, sur les `.tex` des
deux manuels, le guide de l'API, `website/` et `README.md` ; à refaire aussi sur les PDF aplatis.

| Document | Passage | À écrire |
|---|---|---|
| `reconciliation-bancaire.tex`, § des trois critères | « Référence » : « elle contient le numéro de la facture, ou l'inverse (score plein) » | **la règle, une fois** ; les autres y renvoient |
| idem, § de la référence QR | « le numéro contenu dans la référence, ou un début commun de quatre caractères » | numéro complet ; vaut aussi pour la communication |
| idem | référence QR d'un autre logiciel : « même si elle contient le numéro » | ni la communication, alors non lue |
| idem | « La référence ne fait que classer les factures » | la communication non plus : ni montant ni dates élargis |
| idem, § « À score égal » | « la référence QR ou le numéro d'une facture et son montant exact la désigne » | numéro **complet**, dans la référence ou la communication |
| `conseils-d-utilisation-au-quotidien.tex` | `R007` | renvoi à la règle ; la part des fournisseurs ne change pas |
| `faq-et-depannage-utilisateur.tex` | « Le score de la facture est nul » | ni la référence ni la communication ne porte le numéro |
| idem | communication du QR-code : « il lit le numéro de la facture, non le mot qui le précède » | **devient vrai** : la phrase reste, avec un renvoi |
| `facturation.tex`, § de la numérotation | rien aujourd'hui | un numéro porte une lettre et six caractères au moins pour être lu dans la communication |
| `docs/api-external.md`, acceptation d'une proposition | `referenceScore > 0` : « sa référence QR, ou […] son numéro » | `1` et `0.5`, où le numéro se lit, champ `details` ; ⚠️ |

**Relus, rien à changer** : les passages qui disent une facture « désignée par la référence du paiement ou le nom de son
client » (`reconciliation-bancaire.tex`, `faq-et-depannage-utilisateur.tex`, `factures-fournisseurs-et-paiements.tex`) ; les
règles d'affectation, dont *Référence contient* ; la référence RF de la TVA ; la notation des factures fournisseur au guide ;
`facturation.tex`, où la communication du code QR porte le numéro de la facture (deux passages). Le
site et `README.md` n'en disent rien.

## Dev Notes

- **Prestataires** : la réconciliation générique refuse les comptes PayPal, Stripe et Wise (`BANK_ACCOUNT_IS_PROVIDER`).
  Leurs `details`, qui portent des codes internes, n'atteignent pas cette règle.
- **Ce qui change pour les factures et relevés existants** : rien n'est réécrit, aucun rapprochement passé ne bouge. Les
  transactions **en attente** sont notées à neuf à chaque affichage, communication comprise. Une facture désignée jusqu'ici
  par un morceau de son numéro perd 0,20 sur 1 : elle reste candidate et acceptable, mais une autre facture mieux
  désignée peut passer devant, et une règle d'affectation qu'elle écartait avec l'aide du nom (0,50 au total) redevient
  candidate, **derrière** elle. Les numéros déjà émis gardent leur valeur, avec ou sans lettre.
- **Angles morts assumés** : une faute de frappe, ou un numéro coupé par la banque, n'est pas reconnu ; « F-2026-1/F-2026-2 »
  sans espace non plus, ni un numéro derrière un préfixe à barre oblique (« /INV/F-2026-0012 ») ; une numérotation maison à lettre après un point
  (« F-2026-118.A ») cite aussi « F-2026-118 » (écrit au manuel, R1986) ; un document d'un autre créancier peut citer un numéro identique, et le montant reste à vérifier ;
  une QRR rangée derrière une référence non vide n'est pas lue, comme aujourd'hui ; un format réduit à un compteur (« 12 ») se
  reconnaît dans une référence qui contient ce nombre isolé, comme aujourd'hui ; un format fait d'un mot et d'un compteur
  court (« LOYER 1 ») est cité par « loyer 1 et 2 » (revue P1, L1, écrit au manuel, R1992) ; « : », admis dans un numéro,
  n'est pas un séparateur : « F:2026:1 » est cité par « F:2026:1:2 », en échange de quoi « Facture:F-2026-0012 » est reconnu
  (revue P1, L2). Chaque fois une proposition seulement, jamais une acceptation.
- **Sauvegarde, export, audit** : rien ne change ; les notes enregistrées à l'audit suivent la nouvelle règle.
- **Périmètre exclu** : lecture d'un mois dans la communication ; nom du payeur (116-6) ; factures fournisseur ;
  somme de plusieurs factures citées (Epic 117 pour les loyers).

### Écarts entre l'epic et le code

1. La contenance actuelle dans la référence donne la note pleine à un fragment ; l'AC-9 le corrige.
2. La communication n'est ni lue ni affichée, alors que la QR-facture de Kesh y met le numéro.

## Questions au Project Lead (numéros de l'epic)

Aucune ouverte. **Q10** (fin du fragment) et **Q11** (coupe) tranchées le 2026-12-26 : oui aux deux.

## Notes de version

- ⚠️ API : dans une proposition de rapprochement, `referenceScore` d'une facture client change de sens : `1.0` seulement pour
  la référence QR ou le numéro complet, `0.5` pour un fragment, qui valait `1.0`.
- Le rapprochement reconnaît le numéro complet d'une facture client dans la communication du virement, et affiche cette
  communication.
- Un morceau de numéro dans la référence d'un paiement ne suffit plus à désigner une facture client : seul le numéro complet
  compte pleinement. L'ordre des propositions en attente peut changer ; aucun rapprochement passé n'est touché.
- API : `details` dans la transaction d'une proposition de rapprochement.
- Une communication qui cite une facture client payée de quelques centimes en trop (cinq au plus) retient désormais la règle
  d'affectation automatique, à la proposition comme à l'acceptation (`RECONCILIATION_RULE_MASKED`) : le paiement attend votre
  décision.

## Change Log

- 2026-12-26 — Fiche rédigée, sur deux décisions du Project Lead du même jour : numéro dans la communication, nom du
  payeur.
- 2026-12-26 — **Décisions du Project Lead** : Q10 oui, Q11 oui. **Coupe appliquée** : le nom du payeur et la ligne en
  attente d'un geste partent à la 116-6. Critères, anciens → nouveaux : AC-1 à AC-6 et AC-8 inchangés de numéro ; AC-7 et
  AC-8, leur part du nom → 116-6, AC-10 ; AC-9 récrit sans condition ; AC-19 → AC-10 ; AC-10 à AC-18 → 116-6, AC-1 à
  AC-9. Mutations M7 à M11 → 116-6, M1 à M5. **Précision** : la condition d'une lettre et de six caractères ne vaut que
  pour les champs nouvellement lus ; le numéro complet garde la note pleine dans la référence, pour tout format. Release :
  0.31.0. Après la coupe : 10 critères, 7 tâches (T0 à T6), 8 mutations. Aucune passe de validation encore.
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 5,
  prémisses relues au code, aucun réfuté, tous corrigés : portée exacte du numéro (L1) ; au moins une occurrence, M9 (L2) ;
  facture citée déjà réglée (L3) ; ⚠️ sur `referenceScore` (L4) ; test de charge (L5). Après la passe : 10 critères, 7 tâches (T0 à T6),
  9 mutations.
- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p2.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 0. **M1**,
  corrigé : la règle de la contenance restait écrite à des endroits que le T4 ne nommait pas ; une liste close des passages,
  relevée par `grep`, remplace l'énumération, comme en 116-1 et 116-2a. Même classe que le M7 de la passe 1 sur la 116-2b, non
  propagée alors à cette fiche. Section « Écarts laissés » ajoutée. Aucune règle ne change. Après la passe : 10 critères, 7 tâches (T0 à T6), 9 mutations.
- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p3.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2,
  corrigés, texte seul : préfixe à barre oblique aux angles morts (L1) ; deux passages de `facturation.tex` relus et cités (L2).
- 2026-12-26 — **Validation terminée, trois passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/0/5 (Opus 5.6), 0/0/1/0 (Fable
  5.2), 0/0/0/2 (Opus 5.6). Aucun reclassement, aucun recyclage. 10 critères, 7 tâches (T0 à T6), 9 mutations.
- **2026-12-26, développement** : tests rouges, code, écran, guide et manuel ; neuf mutations tuées ; gate ciblé et E2E ciblé
  verts ; gate complet et E2E complet à lancer par l'orchestrateur. Statut `review`.
- 2026-12-26 — **Revue de code, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-5-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 6. Prémisses relues au code, toutes exactes.
  **M1**, corrigé : la garde qui retient une règle lit la communication (`bears_identity_hint`), et le manuel ne nommait que la
  référence et le nom. Aux trois passages cités s'ajoutent, trouvés par `grep`, trois autres de `reconciliation-bancaire.tex` et deux de
  `docs/api-external.md` ; les catalogues n'énoncent pas les critères de cette garde. **L1, L2** : angles morts assumés, une phrase au manuel pour L1.
  **L3** : cas « été-2026-71 été-2026-7 » ajouté, et la mutation « avancer d'un octet » rougit (panique, 1 test sur 146). **L4** : test renommé. **L5** : doc-comment. **L6** : R1988
  précisé, et R1989 de même. Seuls des tests, un commentaire et du texte changent : aucun code de production.
  Gate ciblé : fmt et clippy du workspace verts, 776 tests verts sur 776 (`kesh-reconciliation`, binaires
  `*reconciliation*` de `kesh-api`, `textes_coherents`), manuel compilé hors du dépôt sans référence indéfinie. Ni gate complet ni E2E.
- 2026-12-26 — **Revue de code, passe 2 ciblée** (Sonnet 5.6, sur la remédiation 570af8981..98841690d) : 0/0/0/2, **boucle
  close**. Tendance : passe 1 (Fable 5.2) 0/0/1/6, passe 2 0/0/0/2. L2 corrigé : phrase de l'AC-7 aux notes de version. L1
  porté ici : R1985 à R1992 sont aussi employés, pour d'autres règles, dans `factures-recurrentes.tex` de l'Epic 80 (qui va
  jusqu'à R2018) ; le second arrivé les renumérote à la fusion des deux epics, après recompte. Gate complet et E2E complet en
  file.
- 2026-12-27 — **Close** : gates complets sur `f5c1cb8b5`. gate-ci : 10095 passés, 0 échec, 43 ignorés. E2E complet : 903
  passés, 28 ignorés, 8 échecs : les sept de la KF-029 et `payment-batches.spec.ts:511`, pollution prouvée (vert rejoué seul).
- 2026-12-27 — **AC-1 modifié après la clôture**, sur une remarque de l'agent d'un contributeur, livré dans la branche de la 116-6 : un
  point ne prolonge le numéro que devant un chiffre. Test, M10, manuel (R1986) et guide de l'API accordés.
- 2026-12-27 — **Réunion avec l'Epic 80** (`story/80-lot-loyers`) : les règles R1985 à R1992 de cette story deviennent
  **R2122 à R2129**, dans le même ordre (`reconciliation-bancaire.tex`, `facturation.tex`) ; l'Epic 80 garde les siennes. Les
  entrées qui précèdent citent les anciens numéros.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6 (`claude-opus-5-6`), workflow `bmad-dev-story`, 2026-12-26.

### Debug Log References

**Étape 0** (tête `2c06070cf`). `git diff aa1b9b50a HEAD -- crates frontend docs/manual docs/api-external.md` est vide : les
lignes citées par la fiche n'ont pas bougé. Relu, ligne citée :

- `matching.rs` : `if tx_norm.contains(&inv_norm) || inv_norm.contains(&tx_norm) { return 1.0; }` ; `propose_matches` ne lit
  pas `details` ; `coalesce` rend le premier champ non vide ;
- `camt053/mod.rs` : `t.ustrd_parts.join(" ")`, à défaut `ntry_details` ; `csv/parser.rs` : colonne `cm.details`, sinon vide ;
- `invoice_pdf_service.rs` (sous `routes/`, non `services/`) : « le rapprochement lit le numéro par contenance » ; la même
  phrase figurait à deux autres commentaires du fichier, remis d'accord aussi ;
- `routes/reconciliation.rs` : `TransactionSummary` sans `details`, un seul site de construction.

**Tests existants que l'AC-9 change** (T0) : un seul, `what_is_not_a_valid_qrr_keeps_the_fallback_score` (renommé
`what_is_not_a_valid_qrr_is_judged_by_the_number` à la revue P1), ses deux
affirmations (« 00031 » dans 27 chiffres au contrôle faux, « 5390075 » dans une référence SCOR) passent de 1.0 à 0.5. Les
autres gardent leurs attentes.

**Rouge**, avec une fonction `cites_number` vide : 10 des 146 tests de `kesh-reconciliation`, 6 des 9 tests d'API lancés, 3 tests
Vitest. **Vert** : voir ci-dessous.

**Mutations** (sur `kesh-reconciliation`, 146 tests ; vert rejoué après restauration), toutes tuées par le test que la fiche nomme :

| Mutation | Tests rouges |
|---|---|
| M1 contenance sans borne | 4, dont `numero_plus_long_non_reconnu` |
| M2 borne après seulement | 4, dont `numero_plus_long_non_reconnu` |
| M3 sans la condition de lettre | 1, `numero_sans_lettre_non_cherche` |
| M4 communication lue avec une QRR valide | 1, `qrr_d_une_autre_facture_prime` |
| M5 communication après `coalesce` | 8, dont `reference_sans_rapport_ne_masque_plus` |
| M6 règle étendue aux fournisseurs | 2, dont `fournisseur_inchange` |
| M7 contenance à la note pleine | 2, dont `fragment_dans_la_reference_demi_note` |
| M8 lettre exigée dans la référence | 1, `numero_complet_sans_lettre_dans_la_reference_note_pleine` |
| M9 première occurrence seule | 1, `deux_numeros_cites` |

**Gate ciblé** : `cargo fmt --check` et clippy du workspace verts ; nextest, 840 tests verts sur 840 (`kesh-reconciliation`, binaires
`*reconciliation*` de `kesh-api`, `textes_coherents`, `services_motif`, `services_rollout`, tests `qr_message` et `reminder_qr`) ;
frontend : `check` sans erreur, `lint-i18n-ownership`, Vitest complet (11 124 tests, 617 fichiers), `build`. **E2E**, sur une base et un
port propres : `reconciliation-message-number` (nouvelle), `-show-older`, `-priority`, `-proposal-gap`, sept tests verts. Le
manuel de l'utilisateur se compile, sans référence indéfinie (PDF non commité).

**Non tournés** : le gate complet et l'E2E complet (T6, laissée ouverte), que lance l'orchestrateur.

### Completion Notes List

- **`PaymentTexts`** (écart de forme, sans effet sur les règles) : une première version préparait les textes de la transaction à
  chaque candidate, et le test de charge a dépassé sa borne de 5 s (6,4 s en debug). Les textes sont préparés une fois par
  transaction ; `MatchableDocument::reference_score` prend `&PaymentTexts` au lieu de `&BankTransaction`. Le crate est
  le seul à l'appeler.
- **La référence retenue** suit désormais la même normalisation que le numéro : suites de blancs ramenées à une espace (AC-1).
- **Communication à l'écran** : composant `TransactionDetails.svelte`, sous la contrepartie. Un texte coupé est un bouton
  (`aria-expanded`), qui se déplie au clavier comme à la souris ; un texte qui tient en deux lignes n'est pas un arrêt de
  tabulation. La contrepartie reçoit son propre `data-testid`, que lit désormais `reconciliation-show-older.spec.ts` : la cellule
  entière ne vaut plus le nom.
- **`details` est requis au type TypeScript** : les décors de test le portent, et la revue d'un prestataire, qui partage la
  fenêtre de rattachement, y met une chaîne vide.
- **Liste close des passages** refaite au T0 sur les `.tex`, le guide, `website/` et `README.md`, et sur le PDF aplati du
  manuel : aucun passage de plus. La règle s'écrit une fois, au paragraphe neuf « Le numéro de la facture dans la
  communication du virement » ; les autres y renvoient.

- **Spec E2E** : la saisie manuelle d'un relevé exige une communication ; l'absence se joue avec un relevé CAMT synthétique.
- **« : » dans un numéro** : angle mort assumé (Dev Notes), tranché à la revue P1.
- **Recette visuelle** : captures (repliée, dépliée, courte, absente) hors du dépôt, sous `s116-5/`, thème clair.

### File List

- `_bmad-output/implementation-artifacts/116-5-numero-dans-la-communication.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-api/src/routes/invoice_pdf_service.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`
- `crates/kesh-api/tests/reconciliation_e2e.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `crates/kesh-reconciliation/src/matching.rs`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/faq-et-depannage-utilisateur.tex`
- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`
- `frontend/src/lib/features/provider/ProviderReviewPage.svelte`
- `frontend/src/lib/features/reconciliation/GapTreatmentPanel.test.ts`
- `frontend/src/lib/features/reconciliation/GroupSettlementModal.test.ts`
- `frontend/src/lib/features/reconciliation/LinkSettlementModal.test.ts`
- `frontend/src/lib/features/reconciliation/ManualMatchModal.test.ts`
- `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`
- `frontend/src/lib/features/reconciliation/ReconciliationProposals.test.ts`
- `frontend/src/lib/features/reconciliation/TransactionDetails.svelte`
- `frontend/src/lib/features/reconciliation/TransactionSplitModal.test.ts`
- `frontend/src/lib/features/reconciliation/already-booked.test.ts`
- `frontend/src/lib/features/reconciliation/modals-no-ledger-link.test.ts`
- `frontend/src/lib/features/reconciliation/proposal-gap.test.ts`
- `frontend/src/lib/features/reconciliation/reconciliation.types.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/reconciliation-message-number.spec.ts`
- `frontend/tests/e2e/reconciliation-show-older.spec.ts`
