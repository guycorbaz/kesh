# Epic TVA-4b — registre des choix autonomes et des questions produit

Numéro d'epic à attribuer (clés provisoires `tva4b-…`). Mis à jour **par union** (une entrée par choix, numérotée
`C-<story>-<k>` ; un numéro en double se renumérote). Les choix ne changent pas le comportement du produit tel que la
conception le décrit ; les questions produit sont tranchées comme le dirait la conception, et le développement suit
la proposition en attendant la réponse du mainteneur.

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-4b-comptabiliser` partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`). 84-6a (pièces), 84-6b et 84-7 n'y sont pas encore développées : tva4b-2 et tva4b-3, qui lisent les
  pièces, se développent après la fusion de 84-6a dans `epic/tva-4-depots`, reprise alors dans cette branche.
  Alternative : attendre la fin de l'Epic 84 pour commencer (les fiches peuvent se valider dès maintenant).
- **C-0-2** (kickoff) — **Une seule migration**, dans tva4b-1 : `vat_returns.payment_entry_id` (écriture de paiement
  rapprochée), symétrique de `vat_instalments.payment_entry_id` (conception § 6.3, Epic 87). Motif : savoir qu'un
  décompte est payé sans le déduire du solde du compte de décompte, qui mêle les périodes et les acomptes. Posée dans
  la première story (principe 7 de la conception : tout déclarer d'emblée), bien que tva4b-4 l'écrive.
  Alternatives écartées : lettrage de la ligne du compte de décompte (impossible si le paiement précède la
  comptabilisation) ; recherche du paiement par la transaction bancaire (aucun lien stable). Réversible avant la
  fusion de tva4b-1 (P8).
- **C-0-3** (kickoff) — Les lignes de l'écriture de décompte se tirent de **l'instantané déposé**
  (`vat_return_lines`, montants d'impôt groupés par compte de TVA), non du mouvement du grand livre : l'écriture porte
  ce qui a été déclaré ; un écart entre le grand livre et le déclaré reste sur le compte de TVA, où la concordance le
  montre (conception § 3.2). Alternative : mouvement du grand livre de la période (il comptabiliserait des lignes non
  déclarées).
- **C-0-4** (kickoff) — **Delta** d'un rectificatif ou d'une concordance : ce que porte l'instantané de la version
  (par compte), moins ce que portent les écritures de décompte encore passées (non annulées) des versions antérieures
  de la même période ; pour la concordance annuelle, son delta déclaré (84-5), réparti par compte comme ses lignes
  comptées. Une version antérieure jamais comptabilisée n'est pas déduite : la version courante porte alors tout. La
  fiche tva4b-1 écrit la règle exacte et ses cas (version `superseded` comptabilisée, puis rectificatif).
- **C-0-5** (kickoff) — **Annuler la comptabilisation** se fait par **contre-passation** (geste existant), jamais par
  suppression : la piste d'audit garde l'écriture et son inverse ; `settlement_entry_id` redevient NULL ; refusée si le
  paiement est rapproché (`409 VAT_SETTLEMENT_PAID`) ; soumise aux gels existants. Alternative : suppression d'une
  écriture non lettrée (perte de trace).
- **C-0-6** (kickoff) — **TDFN et taux forfaitaire** : `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` à la proposition et à
  la confirmation, jusqu'à l'Epic 86, qui le lève. Refus de certitude : Kesh ne sait pas encore calculer l'impôt de ces
  méthodes (conception § 6.3, TVA-6.3).
- **C-0-7** (kickoff) — L'écart d'arrondi aux 5 centimes (chiffres 500/510 arrondis, `rounding_5ct` de l'instantané)
  va sur un compte choisi ; Kesh propose le compte des différences d'arrondi existant
  (`company_invoice_settings.default_rounding_account_id`, Story 25-4-c3-a1). Le solde du compte de décompte égale
  alors exactement le montant à payer. Sans compte proposé ni choisi, la confirmation est refusée si un écart existe.
- **C-0-8** (kickoff) — **Date** : la fin de la période (de l'année pour une concordance) est proposée ; l'utilisateur
  peut en choisir une autre (exercice clos, par exemple), avec un avertissement si elle sort de la période ; les
  verrous existants refusent comme pour toute écriture.
- **C-0-9** (kickoff) — Le paiement se propose par une sorte de proposition **générique** `vat_liability` du
  rapprochement (cible : un décompte déposé ; l'Epic 87 y ajoute la cible « acompte »), et non par une route propre :
  le rapprochement ordinaire reste le seul chemin du paiement (conception § 6.3).
- **C-0-11** (orchestrateur, question Q-2-1 de la fiche tva4b-2) — La migration de tva4b-1 crée aussi
  **`vat_return_settlement_cancellations`** (écriture de décompte annulée, sa contre-passation, instant, auteur) :
  C-0-5 remet `settlement_entry_id` à NULL, et sans trace la concordance prendrait l'écriture annulée et son inverse
  pour des lignes non codées sur un compte de TVA. La concordance exclut la paire (elle s'annule) et la nomme. Aucune
  suppression. Alternatives écartées : garder `settlement_entry_id` sur l'écriture annulée (une nouvelle
  comptabilisation n'aurait plus de place) ; reconnaître l'écriture par son libellé (fragile). Réversible avant la
  fusion de tva4b-1 (P8).
- **C-0-12** (orchestrateur, 2026-12-10) — La migration de l'epic s'appelle
  **`20261215000001_vat_return_payment.sql`** (et non `20261214000001_…`) : l'Epic 85 a pris `20261214000001` pour
  `20261214000001_vat_documents.sql`, et deux migrations ne peuvent porter la même version. Fiches, fichier d'epic et
  consignes alignés.
- **C-0-13** (orchestrateur, validation P1 de tva4b-3) — **Échéance et statut du paiement** (`paymentDueDate`,
  `paymentStatus` : ouvert, payé, en retard, rien à payer — `nothing_due`, ajouté à la validation P6 de tva4b-3 ; `interestFrom`) : calculés au serveur (échéance de remise de kesh-core,
  fin février en périodicité annuelle) et rendus par `GET /api/v1/vat-returns/{id}` ; propriétaire : **tva4b-3** (le
  domaine du paiement). tva4b-5 les lit et ne recalcule rien ; il s'aligne sur la forme de tva4b-3 (`notices`,
  proposition structurée). tva4b-3 reste une seule story, avec sa dérogation écrite (découpage 3a/3b proposé par la
  validation, non retenu : il porterait l'epic à huit stories pour un gain d'ordonnancement que la reprise de 84-6a
  rend faible).
- **C-0-14** (orchestrateur, validation P1 de tva4b-1) — tva4b-1 reste une seule story malgré le signal de taille levé par
  sa P1 (23 AC, six zones) : le signal de découpage de `CLAUDE.md` est la non-convergence ou plus de cinq modules ; la
  fiche est à cinq modules de code avec sa dérogation écrite, et la P1 n'a trouvé que des défauts d'origine distincts.
  Le découpage 1a (calcul, propriété, migration) / 1b (routes, AC-21, AC-22) écrit dans la fiche s'applique si la
  sévérité stagne ou remonte à une passe suivante.
- **C-0-15** (orchestrateur, validation P2 de tva4b-4) — Les signaux de découpage levés par les passes de tva4b-1 (P2,
  P3) et de tva4b-4 (P2) ne sont pas suivis : la sévérité baisse à chaque passe (tva4b-1 : 9, 2, 2 MEDIUM ; tva4b-4 :
  1 HIGH et 6 MEDIUM, puis 3 MEDIUM), et le recyclage observé est celui que la passe ciblée sert à attraper
  (`CLAUDE.md`, § La passe ciblée). Découper porterait l'epic à neuf stories en pleine boucle. Les signaux sont
  déclarés au mainteneur ; les coutures 1a/1b et 4a/4b restent écrites dans les fiches.
- **C-0-16** (mainteneur via l'orchestrateur, 2026-12-10) — `vatLiabilityTargetLabel` (libellé d'une cible de
  `vat_liability`) est **posé par tva4b-6** ; l'Epic 87 (87-5b) y ajoute le cas de l'acompte sans le recréer.
- **C-0-17** (mainteneur, 2026-12-10) — **Taux affichés en « 8,1 % » en français** (virgule décimale) ; les autres
  locales suivent leur usage ; à appliquer dans tout texte, écran, manuel et exemple des fiches.
- **C-0-18** (mainteneur, règle d'interface du 2026-12-10) — Un **formulaire de quatre champs ou plus s'ouvre dans un
  panneau de la page**, plus dans une fenêtre ; une **fiche à historique a sa page entière** ; une fenêtre de création
  rapide reste permise, réduite aux champs indispensables. S'applique aux fiches d'écran (tva4b-5, tva4b-6) ; une
  simple confirmation reste un dialogue.
- **C-0-19** (orchestrateur, arbitrage du 2026-12-10) — Les `details` des traces d'audit de l'epic (`vat_return.paid`,
  `vat_return.payment_cancelled`, `vat_return.settled`…) s'écrivent en **snake_case**, comme les traces `vat_return.*`
  existantes (`crates/kesh-api/src/routes/vat_returns.rs:334-341` : `period_start`, `computed_amount_due`…). Les
  constructeurs génériques de tva4b-4 (`paid_audit_entry`, `payment_cancelled_audit_entry`) suivent cette règle ; l'Epic
  87 (acomptes) en hérite.
- **C-0-20** (intégration de tva4b-3, 2026-12-12) — `AppError::VatReturnNotFiled` choisit son message par une **liste
  fermée de la route**, `RouteNonDepose` (`Piece`, `Comptabilisation`, `Paiement` ; `crates/kesh-api/src/errors.rs`),
  au lieu du booléen `settlement` de tva4b-1 : tva4b-3 réemploie le refus pour le paiement d'un brouillon (`PUT
  …/payment`, `GET …/payment/proposal`), et aucun des deux messages existants ne lui convenait (l'un parle de pièce,
  l'autre de comptabilisation). Troisième clé `error-vat-return-not-filed-payment` dans les quatre locales, repli Rust
  identique au français ; code `VAT_RETURN_NOT_FILED`, statut `409` et `details { vatReturnId, status }` inchangés.
  Alternatives écartées : garder le booléen (le paiement aurait dit la règle de la pièce) ; un second booléen (états
  impossibles représentables). Réversible : le choix n'atteint que le texte du message.
- **C-0-21** (orchestrateur, revue de code P2 de tva4b-4, 2026-12-13) — **Signal de découpage déclaré, non suivi** :
  la sévérité stagne (un MEDIUM en P1, un MEDIUM en P2) sur le même sujet, l'ordre des verrous de l'annulation d'un
  rapprochement, et le MEDIUM de P2 naît de la remédiation P1 (sentinelle prise pour toute annulation). La story est
  au bout de son développement, le sujet est unique et borné (deux fonctions) : la remédiation P2 retient le remède
  le plus étroit (sentinelle seulement pour un paiement de TVA, cible lue hors de la transaction) avec un test contre
  une vraie création d'écriture. Si la passe suivante rend encore un MEDIUM sur ce sujet, le geste d'annulation d'un
  paiement de TVA sort en story à part. Déclaré au mainteneur par le coordinateur.
- **C-0-10** (kickoff) — **Sept stories**, solde compris ; epic de fonctionnalité nouvelle, au-delà de la borne de six,
  déclaré au kickoff.

## Questions produit (tranchées en attendant la réponse du mainteneur)

- **Q-0-1** — **Numéro d'epic** : demandé au mainteneur dans le message de début. Clés provisoires `tva4b-…`.
- **Q-0-2** — La référence RF et le montant d'un décompte **payé** (paiement rapproché) ne se changent plus : `409
  VAT_RETURN_PAID` (certitude : le rapprochement accepté se désaccorderait). Pour les changer : annuler le
  rapprochement d'abord.
- **Q-0-3** — **Paiement partiel ou groupé** : la proposition vise un seul décompte et le montant confirmé ; un
  montant différent est proposé avec un score plus bas et l'écart signalé à l'acceptation ; `payment_entry_id` désigne
  le paiement accepté. Un second paiement (complément) passe par une écriture du rapprochement ordinaire contre le
  compte de décompte, sans proposition. Un paiement de plusieurs décomptes à la fois n'est pas proposé (issue à
  ouvrir si le besoin se présente).
- **Q-0-4** — **Intérêt moratoire** (art. 87 LTVA) : l'écran du décompte signale le paiement en retard (après le
  60e jour, art. 86 al. 1) avec la date de départ de l'intérêt, sans le calculer : l'AFC le facture (conception § 3.3).
  L'échéancier complet est l'Epic 87 (87-4).

- **Q-0-5** (question de tva4b-6, tranchée par Beat le 2026-12-13, transmise par le coordinateur) — Un décompte
  déposé **non comptabilisé reste proposé au paiement**, sans refus, **avec un avertissement** « ce décompte n'est pas
  encore comptabilisé », affiché sur la proposition (rapprochement) et sur le panneau du décompte, avec un lien vers
  *Comptabiliser*. Mise en œuvre au lot de la revue P1 de tva4b-6 : un champ ou un avertissement dans la proposition
  servie, l'affichage, les quatre locales, le manuel, un test.

### Choix des fiches (reportés par union)

Les choix et questions des fiches vivent dans leur section « Choix autonomes et questions produit » et ne sont pas
recopiés ici (une seule source) : tva4b-1 (C-1-1 à C-1-27, Q-1-1 à Q-1-5), tva4b-2 (C-2-1 à C-2-14, Q-2-1, Q-2-2),
tva4b-3 (C-3-1 à C-3-29, Q-3-1 à Q-3-6), tva4b-4 (C-4-1 à C-4-30, Q-4-1 à Q-4-3 ; C-4-27 à C-4-30 : ordre des verrous de l'annulation et du lot, précision sans verrou d'intervalle, langue comptable absente en erreur de lot), tva4b-5 (C-5-1 à C-5-16, Q-5-1 à
Q-5-4), tva4b-6 (C-6-1 à C-6-16, Q-6-1, Q-6-2), tva4b-7 (C-7-1 à C-7-13, Q-7-1, Q-7-2). Les choix transverses retenus
par l'orchestrateur sont les C-0-* ci-dessus. Les numéros cités sont ceux des fiches au 2026-12-10 (tva4b-1, tva4b-2 et tva4b-3 : à leur intégration, 2026-12-12) ; la fiche fait foi.
