# Story 87-7a : Contre-passer une transition : à sa date, avec un avertissement si la facture a bougé depuis

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Rédigée le 2026-12-26, refondue le même jour ; **validation terminée**. **P1**, issue #2253. Première des quatre fiches nées de la scission de `87-7-avoir-sous-transition-vivante.md`. Prémisses lues au code de
`6999b55d8` ; l'étape 0 les relit. Choix sous « Choix » (C-7a-k).*

## Story

En tant que **comptable qui annule un changement de mode de décompte**,
je veux **que la contre-passation efface la transition dans sa propre période, et que Kesh m'avertisse si la facture a été réglée ou reprise depuis**,
afin de **ne pas fausser un décompte, ni déclarer une TVA deux fois, ou la perdre, sans le savoir**.

## La règle des quatre fiches

**Une écriture de transition se contre-passe à sa propre date, le 1er janvier de `N`.** Les deux écritures s'annulent dans la même période : la transition est comme
si elle n'avait jamais existé. *(Décision confirmée le 2026-12-26 : Q-7a-1.)*

Aujourd'hui, la contre-passation se date du jour. Faite en août 2027 pour la transition du 1.1.2027, elle laisse −81 au premier semestre et +81 au second. Une garde
entière (D-19, `VAT_TRANSITION_REVERSED_FOR_PIECE`) n'existe que pour ce décalage : elle interdit ensuite d'annuler l'achat, de dévalider la facture ou de dater l'avoir
d'avant, et fait passer un achat par deux écritures de détour. Elle disparaît.

## Contexte (lu au code)

- Une transition écrit **une écriture par pièce**, datée du 1.1.`N` ; l'audit `vat_transition.posted` nomme ses écritures (`vat_mode_transitions.rs`, `ecrire_in_tx`,
  `transitions_lues`, `annee_de_l_ecriture_de_transition_in:298`). Elle s'annule par la contre-passation ordinaire.
- `reverse` (`journal_entries.rs:5432`) appelle `reverse_in_tx` avec `CancellationDating::Today`. `CancellationDating::OriginDate` existe : toutes les annulations de
  règlement l'emploient.
- Les seuls chemins qui contre-passent une écriture de transition sont `POST /journal-entries/{id}/reverse` et `…/reverse-at-next-fiscal-year-start`, à l'écran ou par une clé
  d'API `read-write`. Modifier, supprimer ou recoder est déjà refusé (`409 VAT_TRANSITION_ENTRY`). Les autres appelants (`reverse_in_tx`, `reverse_owned_in_tx`, `delete_in_tx`)
  n'atteignent que des écritures de pièces ; le serveur MCP ne fait que lire.
- **Rien ne signale une facture réglée depuis.** Facture de 1081 (1000 + 81), encaissée en 2027/2, transition du 1.1.2027 contre-passée ensuite :

  | Sens | 2026 | 2027/1 | 2027/2 | En tout | Reste en attente |
  |---|---|---|---|---|---|
  | convenu → reçu | 81 | −81 + 81 = 0 | +81 | **162** | −81 |
  | reçu → convenu | 0 | +81 − 81 = 0 | 0 | **0** | 81 |

  De même après un paiement d'achat (impôt préalable), un escompte, une perte, un avoir, ou quand une autre transition de la facture a suivi. Dans tous ces cas la
  contre-passation seule est fausse : l'avis reste nécessaire. Sans geste depuis, elle est toujours juste.

## Modules

`kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/src/lib/features/{journal-entries,supplier-invoices,vat-mode-transition}`, page `journal-entries/[id]`, manuel et API.
**Aucune migration.**

## Acceptance Criteria

0. **Étape 0.** Relire les chemins au code du jour (`grep -rn "reverse_in_tx(\|reverse_owned_in_tx(\|delete_in_tx(" crates/*/src`), lignes lues au Change Log. Un chemin de plus qui
   atteint une écriture de transition : l'ajouter, ou s'arrêter et le dire.
1. **La date.** `POST /journal-entries/{id}/reverse` d'une écriture de transition emploie `OriginDate`. Toute autre écriture : au jour, inchangé. Les refus existants
   s'appliquent alors au 1er janvier, et chacun a son issue :

   | Refus | Issue (administrateur) |
   |---|---|
   | `409 VAT_PERIOD_FILED` : décompte de cette période déposé | le rouvrir, contre-passer, déposer un rectificatif (ou la concordance annuelle, qui le permet aussi) |
   | exercice clos, ou un exercice suivant clos (`LATER_FISCAL_YEAR_CLOSED`) | les rouvrir, du plus récent au plus ancien |
   | période verrouillée, compte gelé | lever le verrou ou le gel |
   | compte archivé | le réactiver |

   `VAT_PERIOD_FILED` garde son code, mais son texte actuel (« Datez la correction dans une période ouverte ») est impossible ici. Pour une transition, la route rend : « Le décompte
   de la période du { $periodStart } au { $periodEnd } est déposé. Un administrateur doit d'abord le rouvrir ; contre-passez ensuite la transition, puis déposez un rectificatif. »

   Aucun n'est définitif. C'est plus strict qu'aujourd'hui, à dessein : corriger un décompte déposé se fait par un rectificatif, non par un montant glissé dans une autre période.
2. **La route « exercice suivant »** refuse une écriture de transition : `409 VAT_TRANSITION_ENTRY`, « Une écriture de transition TVA se contre-passe à sa propre date : employez
   *Contre-passer*. » Le refus sort **après** les empêchements (`IS_A_REVERSAL`, `ALREADY_REVERSED`) et ne vise, comme les AC-1, 4 et 5, que l'écriture **nommée par l'audit**, non sa
   contre-passation, que `annee_de_l_ecriture_de_transition_in` reconnaît aussi.
   **L'écran** lit un fait neuf du détail de l'écriture, `vatTransitionDate` : la date d'une écriture nommée par l'audit, `null` sinon (contre-passation comprise). Il est lu dans la
   transaction de `ecritures::detail` ; le serveur MCP ne l'expose pas. S'il est présent, le bouton « exercice suivant » et son motif sont absents, et la fenêtre dit « une écriture
   inverse au { $date }, date de la transition » au lieu de « à la date du jour ». `isVatTransitionEntry` ne convient pas : un exercice clos masque son motif.
3. **La garde D-19 est retirée en entier** : `refuser_si_contre_passee_apres_in`, `contre_passation_qui_deplace_in`, `contre_passation_de_la_piece_in`, `origine_differee_in`, l'erreur et
   le motif `VAT_TRANSITION_REVERSED_FOR_PIECE` (`cancelBlockedBy` compris), leurs clés dans quatre langues, leurs types et tests d'écran, le détour en deux gestes du manuel. Aucune
   version publiée n'a écrit de transition : aucun livre réel ne porte une contre-passation à une autre date. Après la contre-passation, l'avoir, la dévalidation, l'annulation et le
   repassage en brouillon d'un achat suivent leurs règles ordinaires. **Sous transition vivante**, ils restent refusés (`VAT_TRANSITION_POSTED_FOR_PIECE`, inchangé ici).
4. **Le déclencheur de l'avis** (C-7a-2). La facture de l'écriture a, **depuis** cette transition, au moins un geste **encore en vigueur** : règlement, escompte ou perte
   (`invoice_settlements`) ; paiement d'achat (statut `paid`) ; avoir émis (possible après 87-7b2, dont un test prouve cette branche) ; autre écriture de transition vivante.
   **« Depuis »** : l'**identifiant** de l'écriture du geste est plus grand que celui de la transition, jamais la date (une transition se confirme souvent après des paiements de
   janvier). Aucun calcul du différé, du reste dû ni de l'effet.
5. **Verrou et version** (C-7a-3). `reverse` cherche, **avant d'ouvrir sa transaction** mais dans la fermeture de `retry_on_deadlock`, si l'écriture est nommée par une transition. Si
   oui, la première instruction de la transaction verrouille la pièce (`FOR UPDATE`), et sa `version` est incrémentée après l'écriture (l'`UPDATE` d'`ecrire_in_tx`, mis en commun) : un
   règlement client préparé avant est refusé. Les règlements fournisseur en lot, groupés ou rapprochés ne se gardent pas ainsi : #2267.
6. **Le refus levé par une confirmation** : corps **facultatif** de `/reverse`, `{ "acknowledgeSettledTransition": true }`. Sans lui, `409 VAT_TRANSITION_ENTRY_SETTLED`, rien d'écrit,
   `details { pieceKind, pieceId, pieceLabel, direction, entryDate, period: { from, to } | null, vat: [{ accountNumber, accountName, amount }], since: [{ kind, journalEntryId,
   entryNumber, date }] }` :
   - `pieceKind` : `invoice` ou `supplierInvoice` ; `direction` : celle de l'audit ; `period` : la période du 1.1.`N`, `null` sans réglage de l'année ;
   - `vat` : ce que cette transition a déplacé, valeur absolue de ses lignes `tax` par compte (deux entrées pour une acquisition, vide sans TVA) ;
   - `since` : du plus récent au plus ancien ; `kind` : `settlement`, `write_off`, `payment`, `credit_note`, `transition` ; `date` : celle de l'écriture du geste.

   Confirmée, elle passe : **jamais de blocage**. Les empêchements existants (déjà contre-passée, compte archivé, exercice) sortent **avant** l'avis ; gels et période déposée **après** :
   l'avis se pose donc dans `reverse_in_tx_inner`, entre le contrôle de l'exercice et la création. Il peut ainsi sortir avant
   `LATER_FISCAL_YEAR_CLOSED` (exercice suivant clos), que la création oppose : rien de faux n'est dit, le refus suit la confirmation.
   **Lecture du corps** : en octets, sans regarder le `Content-Type`, par la règle de `parse_cancel_expectation` (`routes/reconciliation.rs`), mise en commun : vide, `{}`, `null`,
   absent, `false` ou non-JSON → non confirmé ; autre type → `400`.
7. **L'audit** `journal_entry.reversed` d'une contre-passation confirmée porte `settledTransitionAcknowledged` avec ces `details`. Sans objet : JSON inchangé.
8. **L'écran** (`confirmReverse`) : sur ce refus, la fenêtre reste ouverte avec un avis (`Notice`, ton attention) ; le bouton devient « Contre-passer quand même ». Annuler efface l'avis. fr-CH :
   - « Depuis cette transition, la facture { $piece } a été réglée, soldée, annulée ou reprise. Contre-passer cette écriture seule ferait compter sa TVA ou son montant deux fois, ou pas du tout. »
   - par compte : « TVA portée au décompte par cette transition : { $amount } ({ $account }) », ou « TVA retirée du décompte… » ; sans TVA : « Cette transition n'a déplacé que le montant hors TVA. »
   - « Période : du { $from } au { $to } », ou « Date de la transition : { $date } » ; puis « Fait depuis : » et la liste, avec genre, date et lien.
   - « Défaites d'abord tout ce qui a été fait depuis, en commençant par le plus récent. Contre-passez ensuite cette écriture, puis enregistrez de nouveau les paiements à leur date. »
     Si `since` contient un avoir, cette phrase devient : « Un avoir émis ne s'annule pas : faites vérifier ce point avant de contre-passer. »
9. **Textes**, quatre langues. `docs/api-external.md` : contre-passation (date, corps facultatif), route « exercice suivant », § « Transition » (`:1668-1700`, le paragraphe « Après la
   contre-passation » disparaît), codes (`:5019` retiré, `:5018`), et les renvois de `:1318`,
   `:1813` et `:1903` ; le détail d'une écriture (`vatTransitionDate`). Manuel (`.tex` seul) : `rapports-comptables.tex:595` et `:597`, `facturation.tex:1180`,
   `factures-fournisseurs-et-paiements.tex:664-681` perdent la date du jour, le détour en deux gestes et l'exception « écrite en reçu ». Le § *Annuler* devient :
   « Une transition s'annule par la contre-passation de ses écritures. Kesh date la contre-passation du 1er janvier, comme la transition : tout se passe comme si elle n'avait pas eu
   lieu. Si le décompte de cette période est déposé, un administrateur le rouvre d'abord ; déposez ensuite un rectificatif. Si la facture a été réglée, soldée ou reprise depuis, Kesh
   vous avertit : défaites d'abord tout ce qui a été fait depuis, en commençant par le plus récent (\S annuler un règlement), contre-passez, puis enregistrez de nouveau les
   paiements à leur date. Si vous avez déjà confirmé, faites de même maintenant : le résultat est le même.
   Contre-passée en entier, la transition se propose de nouveau. » La phrase actuelle « contre-passée après, elle ferait déclarer la TVA deux fois… » est remplacée, non doublée.
   L'écran suit : `vat-mode-transition-cancel-help`, `vat-mode-transition-dialog-once` et les refus `…-posted-for-piece`, qui disent simplement « contre-passez-la d'abord ».
   **Captures** (thème clair) : fenêtre avec la date, avis d'une facture réglée, d'un achat payé, d'une facture sous deux transitions.

## Si l'utilisateur confirme quand même

Kesh écrit la contre-passation exacte au 1er janvier, et l'audit de la confirmation ; rien d'autre. Cette contre-passation ne se défait plus (`IS_A_REVERSAL`). Les décomptes sont alors ceux
du tableau du contexte : 162 ou 0 au lieu de 81.

**Le remède, dans cet ordre** :
1. défaire **tout** ce qui a été fait depuis, du plus récent au plus ancien : escompte ou perte, encaissements, autre transition (la contre-passer) ;
2. **ensuite seulement**, enregistrer de nouveau chaque paiement à sa date. Trop tôt, il est refusé (`409 VAT_DEFERRED_BALANCE_INCONSISTENT`) quand l'attente est encore négative.

Résultat, période par période : convenu → reçu, 81 en 2026 et rien ensuite ; reçu → convenu, 81 à la période du paiement. C'est exactement l'état sans transition.

- Un règlement rapproché s'annule par le rapprochement ; un règlement groupé rouvre toutes ses factures.
- Période du paiement déposée : la rouvrir (administrateur) avant l'étape 1, puis rectificatif. Exercice, verrou, compte bancaire clos : remèdes du § « Annuler un règlement ».
- **Repasser la transition** est possible quand toutes ses écritures sont contre-passées. Une facture réglée en entier n'entre pas dans la nouvelle transition.
- Pas d'écriture à la main : Kesh refuse à la saisie les lignes de TVA en attente (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`).
- Un avoir émis (possible après 87-7b2) ne s'annule pas : le manuel dit « faites vérifier ce point » (87-7b2, AC-6).

## Tests et mutations

Serveur : `vat_mode_transitions_e2e.rs` ; formulaire lu période par période, montants en dur.

| Test | Ce qu'il prouve | Mutation qui doit le faire rougir |
|---|---|---|
| T-1 (AC-1) au 10.8.2027, contre-passer la transition du 1.1.2027, dans les deux sens, client et achat ; écriture ordinaire | datée du 1.1.2027 ; 2027/1 0, 2027/2 0, attente d'origine ; ordinaire : au jour | M-1 : `Today` gardé ; M-1b : toute écriture à sa date |
| T-2 (AC-1) décompte 2027/1 déposé, puis rouvert ; exercice 2027 clos ; 2028 clos ; verrou ; compte gelé | refus existants, texte propre du décompte déposé, rien d'écrit ; `201` après réouverture | M-2 : refus contourné par la date du jour ; M-2b : texte ordinaire gardé |
| T-3 (AC-2) route « exercice suivant » : transition, sa contre-passation, écriture ordinaire ; `vatTransitionDate` des trois, et d'une transition dont l'exercice est clos | `409 VAT_TRANSITION_ENTRY` ; `IS_A_REVERSAL` ; `201` ; date, `null`, `null`, date | M-3 : refus oublié ; M-3b : contre-passation prise pour une transition |
| T-4 (AC-3) après la contre-passation : avoir daté de 2026, dévalidation, annulation et brouillon d'un achat écrit au convenu | acceptés ; TVA retirée à la date de chaque geste, 2027 à 0 | M-4 : garde D-19 gardée à un appelant |
| T-5 (AC-4, 6) avis : encaissée en entier, en partie, perte, groupé, achat payé, acquisition, sans impôt, deux transitions | `409`, `vat`, `direction`, `period`, `since`, rien d'écrit | M-5 : soldes oubliés ; M-5b : paiements fournisseur oubliés ; M-5c : transition suivante oubliée |
| T-6 (AC-4) aucun geste ; encaissement partiel daté de 2027 mais saisi **avant** la transition ; encaissement postérieur annulé ; 2028 puis 2027 contre-passées | `201` sans confirmation, audit inchangé | M-6 : « depuis » lu sur la date ; M-6b : geste annulé compté |
| T-7 (AC-5) règlement validé pendant l'attente du verrou ; groupé client et proposition préparés avant | `409` ; refusés, rien d'écrit ; `version` + 1, achat compris | M-7 : verrou après la première lecture ; M-7b : version non incrémentée |
| T-8 (AC-6) corps vide, `{}`, vide en JSON, vide en formulaire ; non booléen ; autre société ; déjà contre-passée avec geste ; période déposée avec geste | `201` ; `400` ; `404` ; `ALREADY_REVERSED` ; avis, puis `VAT_PERIOD_FILED` | M-8 : `Option<Json<…>>` ; M-8b : avis avant les empêchements |
| T-9 (AC-6, 7, « confirme quand même ») confirmée, session puis clé d'API, deux sens, deux encaissements de 540.50 ; ressaisir trop tôt ; tout défaire puis ressaisir ; de même E avec 2027 contre-passée | montants du tableau, audit ; refus ; état sans transition, **par période** | M-9 : confirmation non transmise ; M-9b : faits absents de l'audit |
| V-1 (AC-2, 8) Vitest de la page, transition d'un exercice ouvert puis **clos** ; `since` avec un avoir | date dans la fenêtre, bouton « exercice suivant » absent, dans les deux cas ; avis, sa phrase propre à l'avoir, confirmation au second clic, effacement | M-10 : confirmation au premier clic ; M-10b : retour à `isVatTransitionEntry` |
| E-1 Playwright, `vat-mode-transition.spec.ts` | de la fiche de l'écriture au `201`, par l'avis | M-11 : clé absente du corps envoyé |
| L-1 (AC-3, 9) clés i18n ; `textes_coherents.rs` : l'API contient `VAT_TRANSITION_ENTRY_SETTLED`, et non `VAT_TRANSITION_REVERSED_FOR_PIECE` | textes présents, code retiré (`grep` sur tout le dépôt, `invoice-cancel.ts` et `supplier-invoice-unvalidate.ts` compris) | M-12 : code laissé à l'API |

Les tests de 87-3a sur la contre-passation au jour et sur D-19 (`vat_mode_transitions_e2e.rs`, vers `:1497`, `:1732`, `:1768`, `:1818`, `:1894`, `:1936`, `:2243`) changent de sens ou
disparaissent ; chacun est nommé au Change Log.

## Laissé ouvert

- **Course des règlements fournisseur** (lot, groupé, rapprochement) avec une contre-passation ou une confirmation de transition : quelques millisecondes, déjà présente ; #2267, P2.
- Kesh ne défait pas lui-même ce qui a été fait depuis.

## Dépendances et taille

Aucune fiche avant elle ; les trois autres s'appuient sur sa datation. **Moyenne** : une datation, une garde retirée (beaucoup de suppressions), un avis ; environ 22 fichiers.

## Notes de version

- **Contre-passer une transition de TVA** : la contre-passation se date de la transition. Si la facture a été réglée ou reprise depuis, Kesh avertit et demande de confirmer. ⚠️ **API** :
  `POST /journal-entries/{id}/reverse` peut rendre `409 VAT_TRANSITION_ENTRY_SETTLED` pour ces écritures ; `acknowledgeSettledTransition: true` lève le refus. Le détail d'une écriture
  porte `vatTransitionDate`. (#2253)

## Choix

- **C-7a-1** — Refus levé par une confirmation du serveur, non un avis de l'écran seul : une clé d'API est avertie elle aussi.
- **C-7a-2** — Un fait simple déclenche l'avis, aucun effet n'est calculé.
- **C-7a-3** — Verrou de la pièce en première instruction, et version incrémentée : les barrières que les règlements emploient déjà.
- **C-7a-4** — La date de la transition, pour elle seule : c'est une correction du passé, non un fait du jour.

## Question au décideur TVA

- **Q-7a-1** — Quand on annule l'écriture du changement de mode, Kesh l'efface à sa propre date, le 1er janvier. Si le décompte de cette période est déjà déposé, il faut le rouvrir et déposer un
  rectificatif. Est-ce juste, même quand l'annulation est faite des mois plus tard ? *Recommandation* : oui, c'est une erreur corrigée dans sa période. **Confirmée le 2026-12-26.**

## Dev Agent Record

**T0.** Prémisses de la fiche relues au code, aucune fausse. Le défaut (contre-passation après encaissement : 162 puis 0 au lieu de 81) a d'abord été
reproduit par un test rouge sur le code d'avant.

**Livré.** `journal_entries::reverse_confirmed` aiguille une écriture de transition vers `reverse_transition_in_tx` : pièce verrouillée en première
instruction, contre-passation à la date de l'écriture, avis (`gestes_depuis_in`), version de la pièce incrémentée. La garde D-19
(`VAT_TRANSITION_REVERSED_FOR_PIECE`) et ses textes sont retirés. Écran : `SettledTransitionNotice.svelte`. Aucune migration.

Gate commun aux deux stories (87-7a et 87-7c), au code des deux réunies, le 2026-12-26 :

- fmt et clippy du workspace (toutes cibles) : verts.
- nextest `kesh-db`, `kesh-api` et `kesh-i18n` entiers : 8164 exécutés, 8157 passés, 29 ignorés, **7 échecs**, tous dans des gardes à liste close que
  le changement devait mettre à jour (`arrondi_centime_garde`, `bank_account_closed_inventory`, `cancellation_dating_today_lexical`,
  `ecritures_de_documents_closes` ×2, `loader` ×2). Listes corrigées, sans toucher la production ; ces quatre binaires et `kesh-i18n` rejoués :
  68/68. **Le lot entier n'a pas été rejoué après cette correction** : il l'est au gate d'intégration.
- Front : `check` sans erreur, `lint-i18n-ownership` vert, Vitest 11639/11639.
- E2E partiel : `vat-mode-transition.spec.ts`, 11/11. La suite E2E complète n'a pas tourné.
- Commit de 87-7a seul (arbre sans 87-7c) : clippy des trois crates vert, `vat_mode_transitions_e2e` et `textes_coherents` 161/161, Vitest ciblé 2924/2924.

**Mutations jouées, toutes rouges** : M-1 (qui couvre M-2, le jour au lieu de la date), M-1b, M-2b, M-3, M-3b (sur le prédicat partagé
`ecriture_nommee_in`), M-4, M-5, M-5b, M-5c, M-6, M-7, M-7b, M-8, M-8b, M-9, M-9b, M-10, M-10b, M-11 (E2E), M-12. **Non jouée** : M-6b — les gestes se
lisent aux lignes de règlement en vigueur, qu'une annulation supprime ; il n'y a pas de filtre à retirer. Son cas est testé.

**Écart** : T-7 — « groupé client et proposition préparés avant » n'est prouvé que par la `version` incrémentée et par le `409` d'un règlement direct
préparé avant : l'acceptation d'une proposition ne porte pas de version attendue, le cas ne se prépare pas par l'API.

**Limite** (revue de code P1, L-2) : un geste survenu entre l'avis et *Contre-passer quand même* est confirmé sans avoir été montré ; l'audit de la
contre-passation nomme tous les gestes.

**Laissé en l'état** (L-6) : `journal_entries::reverse`, enveloppe d'une ligne de `reverse_confirmed`, n'est plus appelée que par des tests, une cinquantaine de
sites dans trois crates ; la retirer toucherait une vingtaine de fichiers sans rien changer au produit.

**Captures** (thème clair, hors dépôt, `epic-87/87-7/captures/`) : 04, 08, 09, 30 à 33.

## Change Log

- 2026-12-26 — Fiche rédigée, scission de 87-7 (objet 4), sur le code de `6999b55d8`. Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P1 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW ; neuf constats confirmés au code, aucun réfuté, tous remédiés. L'AC-1 est
  récrit : la règle se lit au grand livre (L-2, L-3, L-5), et le verrou de la pièce ouvre la transaction (L-1). Le drapeau proposé en M-1 est
  remplacé par `amountDue`.
- 2026-12-26 — Validation P2 : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW. Fiche **simplifiée** sur décision : l'avis se déclenche sur un geste fait depuis,
  sans calcul d'effet. M-2 traité (version de la pièce, T-7b) ; L-5 traité (AC-2). Tombent avec le calcul : M-1 (différé pris à 0), L-1 (base au
  centime), L-2 (codes cumulés par effet), L-3 (différé illisible d'une pièce soldée ; T-2 prouve la confirmation), L-4 (texte de
  l'effet illisible), L-6 (tolérance), L-7 (perte sans impôt), L-8 (phrase « 0.00 »). Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P3 : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 9 LOW, tous confirmés. M-1 : la version ne garde que les chemins client, course fournisseur hors
  périmètre (issue à ouvrir). L-1 à L-3, L-5 à L-9 corrigés ici, L-4 dans 87-7b2. Section « Si l'utilisateur confirme quand même » et son paragraphe au manuel
  ajoutés sur demande de la relecture (T-5c). Rien n'a été compilé ni exécuté.
- 2026-12-26 — **Refonte** sur décision (contre-passation à la date de la transition) : garde D-19 et route « exercice suivant » retirées pour ces écritures. Validation P4 : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 7 LOW ; M-1 (ordre des gestes), L-1 à L-7 traités, M-2 (périodes) sans objet avec la nouvelle date. Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P5 : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW, confirmés au code et corrigés : `vatTransitionDate` (M-1), L-1 à L-7 ; et L-3 de la relecture de 87-7b2 (avis après un
  avoir). Aucune règle changée. Rien n'a été compilé ni exécuté.
- 2026-12-26 — **validation terminée** : dernière relecture ciblée 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, intégrés (la facture réglée en entier hors de la nouvelle transition ;
  l'avis peut précéder `LATER_FISCAL_YEAR_CLOSED`).
- 2026-12-26 — **Développement.** AC-0, appelants relevés : `reverse_in_tx(` `reconciliation_cancel.rs`, `grouped_settlements.rs` ×2, `journal_entries.rs` ;
  `reverse_owned_in_tx(` `vat_returns.rs`, `invoice_settlements_write.rs`, `supplier_invoices.rs` ×2 ; `delete_in_tx(` `invoices.rs`, `supplier_invoices.rs` ×2,
  `journal_entries.rs` : aucun chemin de plus que la fiche.
  - Tests de 87-3a et 87-6 qui changent de sens (contre-passation à la date de la transition, garde D-19 retirée) : `convenu_vers_recu_gestes_sur_une_piece_transitionnee`,
    `recu_vers_convenu_gestes_sur_une_piece_transitionnee`, `convenu_vers_recu_avoir_date_de_l_annee_convenue`, `fournisseur_annulation_et_brouillon_apres_contre_passation`,
    `recu_vers_convenu_tva_d_importation_jamais_transferee`, `concordance_apres_un_geste_antidate_sur_une_piece_en_recu`, `piece_revalidee_apres_une_transition_contre_passee`,
    `deux_transitions_vivantes_qui_s_annulent` ; `convenu_vers_recu_avoir_sans_transition_vivante` (commentaire seul) ;
    `avoir_et_devalidation_dates_avant_la_contre_passation`, renommé `avoir_et_devalidation_apres_la_contre_passation`. Retiré : `fournisseur_le_chemin_apres_contre_passation`.
  - Tests neufs de `vat_mode_transitions_e2e.rs` : 13 ici, 11 dans 87-7c ; de 69 à 92 (69 + 24 − 1).
- 2026-12-26 — **Revue de code P1** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW. M-1 : le manuel disait encore « datée du jour » à toute contre-passation depuis la fiche ;
  exception écrite aux cinq endroits, et à un sixième trouvé en cherchant la même affirmation (manuel d'administration, date de Zurich). Ni le guide de l'API ni
  les aides à l'écran ne l'affirment. L-1 : les deux refus d'exercice clos disent la contre-passation « datée du jour » et la réouverture, quatre langues.
  L-3 : manuel. L-4 : achat reçu → convenu, payé par lot, à T-5. L-2, L-5, L-6 : écrits au Dev Agent Record.
- 2026-12-26 — **Revue de code, passe ciblée** (avec 87-7c) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW ; le MEDIUM et trois LOW dans 87-7c. Ici : le refus
  d'exercice ultérieur clos dit « en général… sauf une transition TVA », quatre langues (P2-4) ; manuel (P2-5, P2-6).
  Lot commun aux quatre stories, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers :
  8603 exécutés, 8601 passés, 30 ignorés, **2 échecs**, deux attentes fausses de tests neufs (l'une à T-2 de 87-7c, l'autre à la revue P1 de 87-7b2), corrigées ; `vat_mode_transitions_e2e` et
  `test_schema_guard` rejouées : 148/148, aucune ligne de production changée depuis le lot. Front : `check` sans erreur, `lint-i18n-ownership` vert,
  Vitest 11635/11635. E2E partiel : `vat-mode-transition.spec.ts` et `vat-received-screens.spec.ts`, 13/13. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
- 2026-12-26 — **Revue de code P3, ciblée** (les trois remédiations de P2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés dans la story. L-2 : le manuel (*Annuler*) dit que les chiffres 200 et 235 portent chacun le montant repris après une transition reçu → convenu, la TVA due restant la même. L-1 est à 87-7b2, L-3 à 87-7c. Aucune ligne de production changée.
  Boucle terminée, `done`. Lot commun avec 87-7, 87-8 et 87-9, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers : 9930 exécutés, 9929 passés, 30 ignorés, **1 échec** (`arrondi_centime_garde` : un `{:.2}` de 87-8, remplacé par `format_two_decimals`) ; après cette correction, clippy et 2642 tests rejoués, tous verts (gardes, factures, ventes, avoirs, TVA, unités de `kesh-db`), non le lot entier. Front : `check`, `lint-i18n-ownership`, Vitest 11640/11640. E2E partiel 22/22, et 2/2 en allemand ; après lui, le front n'a changé que par des gardes et le renommage d'une variable. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
