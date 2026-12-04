# Story 67-1 : Comptabiliser les frais de rappel encaissés (#401) — fiche mère

Status: split

*Fiche créée le 2026-11-29, Epic 67 « Écritures justes, suite ». Priorité **P1** (#401, reclassée par le Project Lead le 2026-11-26). Migration : oui, non breaking (67-1a, deux colonnes). **Découpée le 2026-11-29 (D8)** : cette fiche ne se développe pas ; elle garde l'origine, les décisions et le rapport de validation. **La D27 (Project Lead, 2026-12-01) fait foi** : frais comptabilisés à l'encaissement seulement ; elle remplace la D24.*

## Filles

- [67-1a — le serveur](67-1a-frais-de-rappel-serveur.md) : aucune écriture à l'envoi (D27) ; encaissement qui solde la facture puis porte l'excédent au produit des frais, jusqu'à hauteur des frais non encaissés (D9, D27), au règlement, au rapprochement, au règlement groupé et au rattachement ; QR à reste dû + frais non encaissés (D10, D17) ; garde H1 et paiement exact (D6) ; refus d'annuler un rappel dont les frais sont encaissés (D12) ; champ « frais » des rappels unitaires (H-P2-1, accepté). Statut `drafted` (validations D27 du 2026-12-01 : P1 0/1/4/6, P2 0/0/5/8, P3 0/0/1/5, P4 0/0/1/4, P5 0/0/1/4, P6 0/0/1/3 ; D28 et D29 portées, décisions figées par le Project Lead, pas de découpage ; signal de recyclage déclaré en P4, P5 et P6 ; passe P7 due).
- [67-1c — frais restés dus](67-1c-frais-de-rappel-dus.md) : **retirée par le Project Lead le 2026-12-01 (D27)** : sans créance des frais, il n'y a ni frais « dus » au grand livre, ni abandon, ni D21 ni D22. Statut `retired`, texte gardé.
- [67-1b — l'écran](67-1b-frais-de-rappel-ecran.md) : dialogue de règlement, champ « frais » des dialogues de rappel unitaire, réglage du compte, libellés, manuels, notes de version. Statut `drafted`, dépend de la 67-1a.

## Story

En tant que comptable dont le client paie le montant d'un rappel, frais compris, je veux que Kesh **enregistre le paiement en entier** — le reste dû soldé, les frais en produit — afin que le produit encaissé ne reste ni refusé ni saisi à la main hors des règlements.

## Décisions du Project Lead (2026-11-29)

- **D1 — TVA** : frais hors du champ de la TVA (art. 18 al. 2 let. i LTVA) ; Kesh l'applique par défaut et le manuel l'écrit.
- **D2 — compte de produit désigné par la société** (paramètres des rappels, colonne `fee_income_account_id`) : migration non breaking, P1 à P8.
- **D3 — écriture à l'encaissement**, en une seule écriture (banque au payé, créance au réglé, produit des frais).
- **D4 — paiement partiel des frais accepté** : l'excédent au-delà du reste dû, borné par les frais non annulés, va au produit ; le solde des frais est abandonné.
- **D5 — priorité gardée en P1.**
- **D6 (H2)** : la proposition automatique du rapprochement n'accepte que le montant **exact**, reste dû avec ou sans les frais. Un paiement partiel des frais ne passe que par le règlement manuel (« c'est à l'utilisateur de trancher en cas de doute ») ; D4 ne vaut qu'au règlement manuel.
- **D7 (D3 revue)** : aucune installation connue n'est touchée ; ni détection ni procédure de rattrapage ; une ligne dans les notes de version suffit.
- **D8 (M6)** : découpage en 67-1a (serveur) et 67-1b (écran, manuels, notes), la 67-1b dépendant de la 67-1a.

D6 à D8 font foi sur toute formulation antérieure.

## Validation P1

*Passe P1 du 2026-11-29 (Opus, lecture seule du code au commit `399a9291f`) : **0 CRITICAL, 2 HIGH, 6 MEDIUM, 4 LOW**. Remédiée dans les filles :*

- H1 (règle d'affectation qui écrit faux au paiement `reste dû + frais`), H2, M1 à M5, L1 à L4 : 67-1a (H2 : D6) ; M6 (frontend) : 67-1b ; les manuels (L1, L3) : 67-1b.
- Axes non exercés : PDF des manuels et manuels DE/IT/EN ; commande P6 ; squash `crates/kesh-db/test-schema/` ; corps de `reverse_owned_in_tx` ; `reconciliation_cancel.rs` en détail — repris au développement (T0).
- Une passe P2 (Sonnet) reste à faire sur chaque fille.

## Change Log

- 2026-11-29 — Validation P1 (Opus) : 0/2/6/4, remédiée ; découpée (D8) en 67-1a et 67-1b.
- 2026-11-30 — Découpage D15 (2026-11-30) ; P4 0/0/5/4 répartie : 67-1a allégée, 67-1c créée.
- 2026-11-30 — **Refonte D24** : 67-1a et 67-1c réécrites (frais comptabilisés à l'envoi, créance ouverte, abandon par écriture) ; D25 portée dans la 67-1a ; voir *Note de refonte D24*. Les deux filles repassent `drafted`, validation à reprendre.
- 2026-12-01 — **Décision D27 du Project Lead du 2026-12-01** (retour sur la D24 ; motifs : la complexité, la prudence de l'art. 960 CO) : frais comptabilisés à l'encaissement seulement. D24, D25, D26 et la Proposition M-P2-3 de la 67-1a marquées « remplacée par D27 », non effacées ; H-P2-1 acceptée (champ « frais » des rappels unitaires) ; liste des frais impayés et suggestion à la facture suivante **écartées par le Project Lead** le même jour. 67-1a réécrite (migration de la branche gardée telle quelle, deux colonnes) ; 67-1c proposée au retrait ; 67-1b alignée. Les trois filles au statut `drafted` : validation complète due.

## Décisions du Project Lead, suite (2026-11-29)

- **D9 — imputation** : tout paiement inférieur ou égal au reste dû s'impute **d'abord sur la facture** (paiement partiel ordinaire, état « Partiellement payée ») ; seul l'excédent au-delà du reste dû va aux frais, borné par les frais non annulés. Un paiement égal aux frais n'est donc qu'un paiement partiel de la facture. Le manuel le dit, en citant l'art. 85 al. 1 CO (imputation sur les frais d'abord) comme une faculté du créancier que Kesh ne pratique pas.
- **D10 — la QR-facture du rappel porte le reste dû plus les frais cumulés non annulés** (aujourd'hui le reste dû seul, `invoice_pdf_service.rs:198-200`) : « si le QR n'inclut pas le montant du rappel, il ne sera jamais payé ». Même référence QR que la facture, pour que le rapprochement reconnaisse le paiement exact (D6). À traiter dans la 67-1a (rendu serveur), avec les tests de rendu des rappels (golden, avant/après) et la question des PDF de rappels déjà émis (régénérés à la demande ?), à vérifier au T0.
- **À trancher** : refuser l'annulation d'un rappel dont les frais sont encaissés (`REMINDER_FEE_COLLECTED`, proposé ; recommandation de l'orchestrateur : refuser).
- **À vérifier à la validation** : qu'une facture « Partiellement payée » entre dans les candidates au rappel ; que le rappel prend le reste dû du jour de son émission.
- **Constat du Project Lead** : aucun rappel n'a encore été émis sur les installations connues → pas de PDF de rappel déjà émis à reconsidérer (D10).
- **D11 — paiement partiel du montant d'un rappel** : (1) au plus le reste dû → paiement partiel de la facture (D9), les frais restent dus et réapparaissent au rappel suivant ; (2) plus que le reste dû mais moins que le total → la facture est soldée, l'excédent va aux frais (D4, règlement manuel seulement, D6), **le solde des frais est abandonné** (jamais une créance) ; une « facture des frais restants » reste hors de la première version (issue si un besoin se présente).
- **À vérifier à la validation** : ce que le rapprochement fait aujourd'hui d'un paiement **partiel portant la référence QR** de la facture (proposé comme paiement partiel, ou renvoyé au règlement manuel ?) ; la même règle doit valoir avec la nouvelle QR du rappel.
- **Lien avec #1804** (paiement en double, ouverte le 2026-11-29, P2) : même chemin faux que H1 (une règle d'affectation qui prend un paiement destiné à une facture). La garde étendue de la 67-1a ne couvre que « reste dû + frais » ; écrire la garde de façon à pouvoir l'étendre au trop-perçu sur facture soldée (#1804), sans le traiter ici.

- **D12 — refus d'annuler un rappel dont les frais sont encaissés** (`REMINDER_FEE_COLLECTED`), décision du Project Lead du 2026-11-30 : « un rappel dont les frais ont été payés est une écriture comptable valide ». Pour revenir en arrière, on annule d'abord l'encaissement (contre-passation), puis le rappel. Remplace la mention « décision en attente » de la 67-1a (règle M5, AC 6, T3).

- **D13 — frais de rappel dus après un paiement du seul reste dû** (Project Lead, 2026-11-30 : « si un rappel pour une facture de 100 est envoyé avec 20 de frais, cela devient une facture de 120 ; si le client ne paye que 100, il reste 20 à payer ») : la facture passe à l'état **« Payée, frais de rappel dus : F »** (visible en liste et en fiche), les frais **restant hors des livres** (aucune créance, aucune écriture) tant que l'utilisateur n'a pas décidé. Remplace l'« abandon sans trace » de D11 (2) et le cas P = R relevé par la validation P3.
- **D14 — gestes sur les frais dus** : (a) **abandonner les frais** — un geste, sans écriture (jamais comptabilisés) — dans la **67-1a** ; (b) **rappel du solde des frais** (QR des seuls frais, même référence) et (c) **report sur une facture suivante** du client (Kesh **propose** une ligne « Frais de rappel de la facture N », jamais d'office) — **hors de la 67-1**, dans une issue dédiée, pour une release suivante.
- **Variante écartée** : passer les frais en créance dès l'envoi du rappel (plus fidèle au droit, mais produit non encaissé et annulation des rappels plus complexe).

- **D15 — découpage de la 67-1a** (Project Lead, 2026-11-30, signal de la règle de splitting : P3 et P4 à 5 MEDIUM chacune, nés des règles neuves D13/D14) : la **67-1a** garde le cœur du P1 (QR à reste dû + frais, D10 ; paiement exact reconnu, D6 ; garde de la règle d'affectation, H1 et `load_rule_mask` ; imputation sur la facture d'abord, D9 ; refus d'annuler un rappel encaissé, D12, confirmée le 2026-11-30 dans sa version prudente (voir plus bas)) ; une **67-1c** porte l'état « Payée, frais de rappel dus » (D13) et le geste d'abandon (D14 a), avec les MEDIUM de la validation P4 qui les concernent (M-P4-1, M-P4-2, M-P4-4) ; elle part le 2026-12-04 si elle est close à temps, sinon avec #1809.
- **D16 — un abandon de frais est réversible** (geste « rétablir les frais », sans écriture, tracé au journal d'audit ; dans la 67-1c).

## Décisions du Project Lead, suite (2026-11-30, soir)

- **D12 confirmée, version prudente (67-1a)** : tant que des frais sont encaissés sur la facture (`Σ fee_amount > 0`), **aucun** de ses rappels non annulés ne s'annule sans annulation préalable de l'encaissement.
- **D17 — message libre de la QR du rappel (67-1a)** : la QR de chaque rappel porte « Rappel N de la facture X » dans son message libre (la référence reste celle de la facture, pour le rapprochement). Le champ n'est pas garanti jusqu'au relevé : Kesh ne s'y fie pas seul.
- **D18 — imputation des frais aux rappels confirmée par l'utilisateur (67-1c ou issue)** : au règlement, Kesh **propose** l'imputation des frais encaissés aux rappels (d'après « Rappel N » s'il est arrivé, sinon du plus ancien au plus récent) ; **l'utilisateur confirme** ; seuls les rappels dont les frais sont confirmés payés deviennent non annulables (« c'est à l'utilisateur de confirmer »).
- **D19 — remplacée par D27 (2026-12-01)** : des frais non payés ne sont jamais comptabilisés, quelle que soit la date du paiement. Texte d'origine : **paiement croisé avec le rappel (67-1c)** : si la date de valeur du paiement est antérieure ou égale à la date d'envoi du rappel, les frais de ce rappel **ne sont pas dus** ; la facture est payée, Kesh le signale par une mention, sans écriture.
- **D20 — paiement de la facture après le rappel, sans les frais** : relève de D13 (« Payée, frais de rappel dus ») dans la 67-1c ; la **67-1c passe en priorité juste après la 67-1a**, pour sortir ensemble le 2026-12-04 si possible (sinon, entre-temps, un paiement du reste dû solde la facture sans trace des frais — aucune erreur dans les livres).
- **Test demandé (M-P5-2)** : `sum_fees_deduped` compte une seule fois un niveau ré-émis et écarte les rappels annulés, avec mutations déclarées (retrait du `GROUP BY`, retrait du filtre `cancelled_at`).

- **D21 — solde par passage en pertes ou par escompte** (Project Lead, 2026-11-30 : « je suis ta recommandation ») : une facture partiellement payée puis soldée par un passage en pertes ou par un escompte vaut renonciation au reste, **frais compris** : les frais ne sont pas « dus » (aucun état « frais dus », aucun abandon nécessaire). 67-1c, M-P1-1.

- **D22 — arrondi et frais bancaires ne sont pas des renonciations** (Project Lead, 2026-11-30) : seuls le passage en pertes et l'escompte (D21) rendent les frais « non dus » ; un solde par arrondi (< 0.05) ou par frais bancaires retenus laisse les frais de rappel **dus**. 67-1c, M-P3-2.
- **D23 — remplacée par D27 (2026-12-01)** (même motif que D19). Texte d'origine : **le paiement croisé ne vaut que pour un paiement qui ne couvre pas les frais** (Project Lead, 2026-11-30) : si le client a payé les frais (reste dû + frais), ils sont acquis et passent au produit (67-1a), quelle que soit la date ; D19 ne s'applique qu'aux frais non payés. 67-1c, M-P3-3.

## Décision D24 — comptabilisation des frais de rappel dès l'envoi (Project Lead, 2026-11-30) — **remplacée par D27 (2026-12-01)**

*Texte gardé pour l'historique ; il ne fait plus foi.*

« Je penche pour l'envoi : de cette manière, on est clean ; ce n'est pas très souvent, et en cas d'audit de la part du fisc, on est couvert. »

- **À l'envoi d'un rappel portant des frais**, Kesh passe une écriture : **créance du client au débit, produit des frais de rappel au crédit** (compte désigné par la société, D2), datée du jour de l'envoi.
- **À l'encaissement**, le paiement solde d'abord la facture (D9), puis la créance des frais : plus de produit passé à l'encaissement.
- **Paiement partiel des frais et abandon** : une **écriture** (réduction du produit ou perte sur débiteurs — à préciser à la fiche, avec la TVA hors champ, D1).
- **Annulation d'un rappel dont les frais ne sont pas encaissés** : contre-passation de l'écriture des frais (règle de la v0.21.0 : date de l'écriture d'origine, exercice clos refusé) ; D12 inchangée pour les frais encaissés.
- **Remplace** : la comptabilisation à l'encaissement de la 67-1a (D2 écriture), le modèle « hors des livres » de D13 et l'abandon « sans écriture » de D14 a et D16 ; D19 (paiement croisé) et D18 (imputation par niveau) restent hors de la story (issues #1810 et à ouvrir).
- **Conséquence** : les fiches 67-1a et 67-1c sont à reprendre ensemble sur ce modèle ; le développement de la 67-1a est arrêté le 2026-11-30 ; la sortie le 2026-12-04 n'est plus garantie (P1 : release dédiée la semaine suivante au besoin).

- **D25 — remplacée par D27 (2026-12-01)** : sans écriture à l'envoi, le blocage n'a plus d'objet propre ; la garde #260 existante (`INVOICE_HAS_REMINDERS`) reste, sans code ni test neuf. Texte d'origine : **remise en brouillon refusée** (Project Lead, 2026-11-30 : « ne pas annuler une facture avec rappel est juste ») : une facture qui a un rappel non annulé portant des frais comptabilisés (D24) ne peut pas être remise en brouillon ; on annule d'abord ses rappels (contre-passation des frais), puis la facture. Code d'erreur constant, AC et test dans la 67-1a.

## Note de refonte D24 (2026-11-30) — **remplacée par D27 (2026-12-01)**

*Gardée pour l'historique ; les fiches ont été réécrites selon la D27 (section suivante).*

Les fiches 67-1a et 67-1c sont réécrites ensemble sur le modèle de D24 ; leurs anciennes versions et rapports de validation restent lisibles aux commits `ecae65e7a` (67-1a) et `5f569f584` (67-1c).

- **67-1a** : l'écriture des frais se passe à l'envoi, dans la transaction qui enregistre le rappel, sur les trois chemins (e-mail unitaire, lot, rappel manuel), avec tous les contrôles du compte et de l'exercice **avant le SMTP** ; l'écriture appartient au rappel (`invoice_reminders.fee_journal_entry_id`, propriétaire neuf) ; une réémission de niveau ne porte pas d'écriture ; l'encaissement crédite la créance, jamais le produit ; l'annulation d'un rappel non encaissé contre-passe ses frais (date d'origine, exercice clos refusé). Quatre modules : pas de découpage. La fiche dit, pour le travail arrêté sur `story/67-1a-frais-de-rappel-serveur` (`c4b822627`), ce qui se garde, se change et se retire.
- **67-1c** : les frais non payés sont une créance ouverte ordinaire (`open_fees`, `dunning_fees_due`) ; paiement des seuls frais ; abandon par **écriture de réduction du produit des frais** (choix justifié dans la fiche : TVA hors champ, renonciation plutôt que perte, un seul compte désigné) ; retour par contre-passation ; D21 en abandon lié au solde ; D22 sans abandon.
- **D25** : le refus de la remise en brouillon est déjà tenu par la garde #260 (`INVOICE_HAS_REMINDERS`, tout rappel, même annulé) ; la 67-1a ajoute le test. Point signalé : avec cette garde, « puis la facture » ne vaut que pour l'avoir.
- **Hors des deux fiches** : D18 (#1810), D19 (issue à ouvrir), #1809 (rappel du solde des frais, report, proposition automatique d'un paiement des seuls frais).
- **Point à soumettre au Project Lead** : le sort des frais posés quand une facture rappelée non payée est annulée par avoir (aujourd'hui : ils restent une créance ouverte, à abandonner ; AC 10 de la 67-1c).
- **Sortie** : le 2026-12-04 seulement si la 67-1a est close et fusionnée à la coupure ; sinon release dédiée (P1).

- **D26 — remplacée par D27 (2026-12-01)** : aucuns frais ne sont comptabilisés avant leur encaissement, il n'y a donc rien à abandonner à l'avoir ; la table `dunning_fee_waivers` et la part de la 67-1c qui en dépend tombent. Texte d'origine : **avoir sur une facture rappelée impayée** (Project Lead, 2026-11-30) : à l'émission d'un avoir qui annule une facture dont des frais de rappel sont comptabilisés et non encaissés (D24), Kesh **propose** d'abandonner ces frais dans le même geste (réduction du produit des frais, 67-1c) ; l'utilisateur confirme ; sans confirmation, les frais restent une créance ouverte. Constat accepté : la garde #260 refuse déjà toute remise en brouillon d'une facture qui a eu un rappel, même annulé (D25 tenue et au-delà).

## Décision D27 — frais de rappel comptabilisés à l'encaissement seulement (Project Lead, 2026-12-01)

Le Project Lead revient sur la D24. **Motifs** : la complexité ; la prudence (art. 960 CO) : un produit incertain ne s'inscrit pas. **La D27 remplace la D24.**

- **À l'envoi du rappel, aucune écriture.** Le rappel garde l'instantané de ses frais (`invoice_reminders.fee_amount`). La QR porte le reste dû de la facture plus les frais non encaissés (D10, inchangée).
- **À l'encaissement** (rapprochement isolé, règlement groupé, rattachement) : le paiement s'impute d'abord à la facture (D9) ; le surplus, jusqu'à hauteur des frais non encaissés, va au compte de produit « frais de rappel » (D2). Le rapprochement exact accepte `R` ou `R + frais` (D6, inchangée).
- **Le client ne paie que la facture** : la facture est soldée, les frais ne sont jamais comptabilisés. Rien à abandonner, aucune écriture.
- **Annulation d'un rappel** : sans effet sur les livres, sauf si ses frais ont déjà été encaissés ; la règle prudente de la D12 reste (refus d'annuler un rappel dont les frais sont payés, version du 2026-11-30 : `Σ invoice_settlements.fee_amount > 0`).
- **Ce qui tombe** : la créance des frais et l'écriture à l'envoi ; la contre-passation à l'annulation d'un rappel ; l'abandon par l'avoir (D26), la table `dunning_fee_waivers` et la part de la 67-1c qui en dépend ; le blocage D25 (la garde #260 existante reste) ; la Proposition M-P2-3 de la 67-1a, sans objet puisque le règlement groupé applique simplement la règle d'encaissement.
- **H-P2-1 acceptée** : un champ « frais » sur **tout rappel unitaire** (e-mail ou manuel), prérempli avec les frais du niveau, modifiable de 0 à ce montant. Le lot garde les frais du niveau. Simple instantané, sans écriture.
- **Écartées par le Project Lead (2026-12-01)** : une liste calculée des frais réclamés et non payés ; une suggestion, à la saisie de la facture suivante d'un client, d'une ligne « Frais de rappel ». Les frais non payés ne sont simplement jamais comptabilisés.

**Sort des décisions antérieures sous la D27** (lecture de l'orchestrateur, à confirmer en validation) : D3 (écriture à l'encaissement) est rétablie dans son principe ; D13, D14 a et D16 (état « frais dus », abandon, rétablissement) restent caduques, la D27 ne les rétablissant pas, et l'affichage d'un état « frais dus » serait la liste écartée ; D21 et D22 sont sans objet (rien à abandonner au passage en pertes) ; D19 et D23 paraissent sans objet (des frais non payés ne sont jamais comptabilisés, quelle que soit la date du paiement) ; D18 reste à #1810.

**Décidé par le Project Lead le 2026-12-01** : un paiement des seuls frais **après** le solde de la facture (`R = 0`) reste **refusé** dans la 67-1a (cas `R = 0` → refus explicite, jamais un 500 ; la contrainte `amount > 0` n'est pas relâchée). Il sera traité par le relevé de compte de l'Epic 72 (#1817).

**Conséquence** : 67-1a réécrite (sa migration de la branche `c4b822627`, deux colonnes, se garde telle quelle) ; 67-1c retirée (décision du Project Lead du 2026-12-01) ; 67-1b alignée ; validations complètes à reprendre depuis une P1.

## Décision D28 — le dernier rappel d'un niveau fait foi (Project Lead, 2026-12-01)

Tranche la question M-P2-5 de la validation P2 de la 67-1a (réémission d'un niveau avec des frais réduits, où le texte du rappel se contredisait avec son total et sa QR).

- **Un rappel réémis remplace le précédent du même niveau.** Son texte, son total et son QR disent les frais du **dernier envoi** du niveau.
- **Les frais non encaissés se calculent sur le dernier rappel de chaque niveau**, et non sur la somme des réémissions ni sur le plus haut instantané : `F` = somme, par niveau, des frais (`invoice_reminders.fee_amount`) du **dernier rappel non annulé** de ce niveau.
- **« Dernier »** = le rappel non annulé de plus grand `id` du niveau, c'est-à-dire celui **enregistré en dernier**, et non celui dont la date d'envoi est la plus récente (**confirmé par le Project Lead le 2026-12-01**). Annuler le dernier rappel d'un niveau redonne la place au précédent non annulé de ce niveau, avec ses frais.
- **Confirmations du Project Lead (2026-12-01)** : (1) **les frais se cumulent d'un niveau à l'autre** : frais du dernier rappel non annulé de chaque niveau, additionnés ; le montant affiché (fiche de la facture, D31) et celui de la QR sont ce cumul, et l'écran le présente comme tel (« niveau 1 : 10.00, niveau 2 : 20.00 ») ; le montant reste **configurable**, par niveau dans les réglages des rappels et par rappel unitaire avec le champ « frais » ; le manuel l'écrit (67-1b, AC 8 et AC 11 e) ; (2) **le refus D12 pour toute la facture est accepté tel quel** (67-1b, AC 14 et AC 11 g).
- **Conséquences assumées** : (1) le champ « frais » d'un rappel unitaire (H-P2-1) peut **réduire** à la réémission les frais réclamés d'un niveau, sans annuler le précédent ; une réémission unitaire sans le champ (aux frais du niveau) les **rétablit** ; le lot ne réémet jamais un niveau (il envoie le niveau suivant le plus haut niveau non annulé) et ne rétablit donc rien (énoncé corrigé à la validation P4 de la 67-1a : la première rédaction prêtait ce rôle au lot) ; (2) un client qui paie la QR d'un rappel **remplacé** à frais plus hauts n'est pas un paiement exact (D6) : il va au règlement manuel, où le surplus au-delà des frais non encaissés reste refusé ; (3) l'émission d'un rappel qui **abaisse** les frais d'un niveau change ce qu'une facture peut encaisser : elle monte `invoices.version`, comme l'annulation d'un rappel à frais (67-1a).

## Décision D29 — un rappel ne se date pas d'avant le dernier de son niveau (Project Lead, 2026-12-01)

Proposée par l'orchestrateur à la validation P4 de la 67-1a, acceptée par le Project Lead : le dernier rappel enregistré d'un niveau doit logiquement porter aussi la date d'envoi la plus récente.

- L'enregistrement d'un rappel (manuel ou envoi) dont la date d'envoi est **antérieure, au jour près** (le jour, non l'heure : le dialogue manuel envoie midi pour une date passée, validation P5 de la 67-1a), à celle du dernier rappel non annulé du même niveau est **refusé**, avec un code dédié (`REMINDER_SENT_BEFORE_LAST`, en 422 comme les refus voisins du rappel manuel : consigne de l'orchestrateur du 2026-12-01) et un message qui nomme la date du rappel existant. Le jour est **celui de Zurich**, que l'historique affiche (validation P6 de la 67-1a). **Confirmé par le Project Lead le 2026-12-01** : un rappel daté du même jour que le dernier du niveau est accepté, seul un jour antérieur est refusé ; l'effet est accepté (seul un Administrateur annule un rappel : un Comptable qui veut enregistrer un rappel papier plus ancien passe par lui), à dire aux notes de version ; **pas de découpage** malgré le signal de recyclage, les décisions de la story sont figées.
- « Dernier » reste le plus grand `id` non annulé (D28). Une date égale passe ; un rappel annulé n'entre pas dans la comparaison.
- En pratique, seul le rappel manuel peut être refusé : un envoi par e-mail porte la date du jour, et aucun rappel n'est daté du futur. La 67-1a porte la règle, l'AC 17 et la mutation m14.

- 2026-12-01 — **Validation P4 de la 67-1a** : « dernier » = plus grand `id` non annulé, **confirmé** par le Project Lead ; conséquence (1) de la D28 corrigée (le lot ne réémet jamais un niveau) ; **D29** décidée et portée dans la 67-1a.
- 2026-12-01 — **Décision D28 du Project Lead** (dernier rappel d'un niveau fait foi) portée dans la 67-1a (calcul de `unpaid_fees`, QR, AC 2, 3, 10, mutations m12 et m13) ; M-P2-5 close.
- 2026-12-01 — **Décisions du Project Lead (suite)** : 67-1c **retirée** (statut `retired`, texte gardé) ; D19 et D23 marquées « remplacées par D27 » ; paiement des seuls frais après le solde : **refusé** dans la 67-1a, traité par le relevé de compte de l'Epic 72 (#1817). Plus aucune question ouverte sur la 67-1.
