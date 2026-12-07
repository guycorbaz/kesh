# Story 96-2-versement-prestataire-ecrit-deux-fois : l'acceptation d'un versement de prestataire refuse d'écrire quand sa réception est déjà passée aux livres

Status: drafted

*Fiche rédigée le 2026-12-07 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur), workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (la story se développera sur `story/96-2-versement-prestataire-ecrit-deux-fois`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1850 (P2, `bug`, milestone v0.26.0)**. Ex-89-3. Modèle de forme : `96-1-lot-reglement-arrondi.md`. Aucune décision de Guy n'est prise sur cette fiche : § *Questions au Project Lead*.*

## Story

En tant que comptable qui reçoit ses versements Stripe, ses retraits PayPal ou ses virements Wise sur son compte bancaire, je veux que **l'acceptation d'un versement dans la revue du prestataire refuse d'écrire quand la réception de ce versement est déjà passée aux livres par la réconciliation bancaire**, pour que le même argent n'entre jamais deux fois au compte de la banque, et que Kesh me dise quelle écriture fait déjà le travail au lieu de la doubler.

## Qui est réellement touché

Établi au code, par lecture (aucun test n'a été joué pour cette fiche : la tâche T1 les écrit).

**Les gestes ordinaires qui produisent le défaut** (les quatre sont nécessaires) :

1. Un compte **Stripe, PayPal ou Wise** est tenu dans Kesh (comptes de prestataire, depuis la **v0.20.0**, 2026-11-27) ; un **versement** (Stripe), un **retrait** (PayPal) ou un virement vers une banque y est `pending` dans la revue du prestataire.
2. Sa **réception** arrive par l'import bancaire ordinaire (CAMT) sur le compte bancaire de destination, et l'utilisateur la **comptabilise par la réconciliation générique avant** d'avoir accepté le versement dans la revue du prestataire : une règle ou *Accepter*, *Écriture manuelle*, *Éclater*. La page générique ne l'en empêche pas : la garde de la 74-2 (#1596, v0.24.0) ne joue que dans l'**autre** ordre (`refuse_if_posted_by_provider`).
3. L'écriture passée sur la réception **ne touche pas le compte du plan du solde du prestataire** (par exemple `D banque / C produit de vente`, `D banque / C compte d'attente`). Quand elle le touche (`D banque / C solde Stripe`), la revue la voit déjà (voir ci-dessous) : **ce cas est couvert depuis la 0.20.0 et n'est pas le défaut.**
4. L'utilisateur accepte ensuite le versement : `accept_payout` (Stripe, `crates/kesh-api/src/routes/stripe.rs:377`) ou `accept_withdrawal` (PayPal, `provider_accept.rs:1985`) écrit `D banque / C solde du prestataire` : **la banque est débitée deux fois** pour une seule entrée d'argent.

**Qui.** Les utilisateurs de comptes de prestataire (le contributeur et son usage de PayPal, Wise, Stripe ; **Guy**, d'après `usage-reel-guy`, n'a pas déclaré de compte de prestataire, mais cette fiche n'a pas consulté la production : Q4). Pas de version antérieure en cause : le défaut date de l'arrivée des comptes de prestataire (0.20.0) ; il est **resté** après la 74-2 (0.24.0), qui n'a fermé que l'autre ordre.

**La saisie actuelle le permet encore : oui.** Rien dans la page générique ne signale qu'un crédit est probablement le versement d'un prestataire en attente ; rien, à l'acceptation du versement, ne regarde une réception déjà passée.

**Après coup, rien ne se voit côté banque.** Pour Stripe, le contrôle de fin de période (`GAP_PAYOUT_WITHOUT_RECEIPT`, `crates/kesh-reconciliation/src/stripe.rs:99`) liste un versement rapproché dont l'écriture n'est pointée par aucune transaction d'un autre compte : c'est exactement l'état laissé (la réception est pointée par l'**autre** écriture), donc un signal existe, mais il dit « sans réception », non « réception déjà comptabilisée par l'écriture N ». PayPal et Wise n'ont pas ce contrôle (`grep` de `without_receipt` : seule la revue Stripe le porte ; **à confirmer à la lecture du dev**). Le solde du compte de banque au grand livre dépasse alors le relevé du montant du versement ; l'erreur se corrige par une écriture (contre-passation), non par Kesh.

**Gravité.** Le défaut fausse les livres (un montant compté deux fois), mais il demande une suite de gestes précise et laisse une trace ; l'issue le classe P2 « à requalifier P1 si un cas réel se présente ». La taille du remède en dépend : un **refus** à l'acceptation, au plus petit nombre de sites, suffit à fermer le chemin ; un remède qui reconnaîtrait la réception sans refuser demanderait une fusion des écritures, que la règle « un appariement automatique propose, il ne crée jamais » interdit.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (`epic/96-corrections-p2`, v0.25.0 puis `19a1a43ed`) le 2026-12-07. `gh issue view 1850` : ouverte, `bug`, `triage`, `P2`, milestone `v0.26.0`, aucun commentaire. **Le défaut est présent, mais plus étroit que l'issue ne le dit.** L'issue affirme qu'une écriture passée sur la réception « n'est vue par aucune revue de prestataire » ; c'est vrai pour une écriture qui ne touche pas le compte du plan du solde du prestataire, **faux pour celle qui le touche** :

- `already_posted_in_review` (`provider_accept.rs:350`) et `rejudge_writing` (`provider_accept.rs:1236`) appellent `reconciliation_link::find_posted_elsewhere(…, t, ledger_account_id du prestataire, …)` (`reconciliation_link.rs:1146`), mode `PostedElsewhere` : une écriture **vivante, hors règlement, dont le mouvement sur le compte du plan du prestataire égale `t.amount` et qui est rapprochée de l'autre côté** (`posted_elsewhere_side`, `:873`). Une écriture `D banque / C solde du prestataire` rapprochée de la réception répond à ces conditions : sa première écriture qui **nomme** la transaction ou, par prudence, qui n'a pas d'identifiant et dont le côté prestataire est libre (`first_naming_entry`, `provider_review.rs:1064`), la fait passer « déjà comptabilisée » (`PROVIDER_TRANSACTION_ALREADY_POSTED`, `provider_accept.rs:1277-1291`).
- Le défaut subsiste donc dès que l'écriture de la réception a pour contrepartie **un autre compte que le solde du prestataire** : la requête ne la cherche que sur le compte du plan du prestataire.

Le manuel écrit déjà ce trou comme une limite (`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` l. 117, « l'**ordre inverse** … la revue ne la voit pas, et écrirait le versement une seconde fois : acceptez le versement d'abord, ou annulez l'écriture de la réception avant de l'accepter »). Le manuel dit que la revue « ne la voit pas » sans distinguer les contreparties : à ajuster (T5). La 74-2 l'a noté comme angle mort L6 (`74-2-versement-stripe-ecrit-une-fois.md`, D3 (iii), Q2) ; #1850 en est l'issue.

## Ce qui se lit au code

1. **Les sites qui écrivent `D banque / C prestataire`.** `write_provider_entry` (`provider_accept.rs:1513`) est appelée quatre fois : `accept_fee` (`:1826`, charge), `accept_rule` (`:1910`, contrepartie de la règle), `accept_withdrawal` (`:2007`, **contrepartie bancaire** choisie par l'utilisateur, `CounterpartyRule::AssetChf`) et `accept_payout` (`stripe.rs:466`, compte de versement réglé, `CounterpartyRule::AssetInCurrency`). Seuls le **versement** et le **retrait** débitent un compte **bancaire** : ce sont les deux sites où une réception peut être déjà passée. La conversion (`accept_conversion`, `:2037`) écrit par `create_provider_conversion_in_tx` : le virement entre deux comptes Wise est traité par #1660 (écrit au CHANGELOG 0.23.0) et hors de cette fiche.
2. **La règle commune du moteur** est `rejudge_writing` (`provider_accept.rs:1236`) : rejuge la transaction, puis refuse `PROVIDER_TRANSACTION_ALREADY_POSTED` (`FAILED_ALREADY_POSTED`, `details: { journalEntryId }`) si une écriture la nomme. La revue lit la **même** décision à la présélection (`already_posted_in_review`, `:350`), pour que la revue et l'acceptation ne divergent jamais. **Un correctif doit rester dans cette symétrie** : une règle de revue et d'acceptation, une seule fonction.
3. **La contrepartie bancaire est connue au moment d'écrire** : `destination_ledger` (Stripe, `stripe.rs:450`) ou `counterparty_account_id` (PayPal, `provider_accept.rs:1985`), avant `write_provider_entry`. C'est le compte du plan que l'écriture **débite** ; c'est celui des comptes bancaires où la réception est arrivée (`reads::bank_accounts_on_ledgers`, `provider_accept.rs:~308`, existe déjà).
4. **La revue ne connaît pas la banque de destination d'un retrait PayPal** : elle est choisie à l'acceptation. Un contrôle fait **à l'acceptation, sous les verrous du lot**, couvre donc les trois prestataires ; une signalisation dans la **revue** (« à examiner ») n'est possible d'emblée que pour Stripe (compte de versement réglé).
5. **Verrous.** `accept_payout` tient le verrou nommé du compte de versement réglé (`with_account_locks`, `stripe.rs:361-375`) : une écriture générique sur ce compte n'est pas concurrente de l'acceptation. PayPal et Wise ne verrouillent pas le compte bancaire de leur contrepartie (`prepare_accept(…, &[])`, `provider_accept.rs:830-835` ; angle mort L5 de la 74-2, déjà écrit, non traité ici).
6. **Index.** `bank_transactions` porte `idx_bank_transactions_company_account_date (company_id, bank_account_id, booking_date)` (`20260504000001_bank_imports.sql:86`) : une lecture par compte et fenêtre de dates est couverte ; **aucune migration attendue**. À confirmer au plan d'exécution de la requête (T2), seul cas où une migration apparaîtrait (release `b`, § *Migration breaking policy*).
7. **Le signe.** Le versement `t` est de montant négatif sur le compte du prestataire ; la réception `R` est de montant `-t.amount` (positif) sur un compte bancaire dont le compte du plan est `L`, le compte que l'acceptation débite. Même devise (le retrait PayPal est refusé hors CHF, `provider_accept.rs:1996` ; le versement Stripe vise un compte d'actif de la devise du solde).

## Les remèdes comparés

**A. Refuser l'écriture du versement ou du retrait quand une réception correspondante est déjà comptabilisée (recommandé).** Avant `write_provider_entry`, aux deux sites `accept_payout` et `accept_withdrawal`, une garde commune : existe-t-il une transaction `R` rapprochée d'une écriture vivante, sur un compte bancaire **ordinaire** (`provider IS NULL`) dont le compte du plan est `L`, de montant `-t.amount`, même devise, dont la date de paiement est à au plus `N` jours de celle de `t`, et dont l'écriture n'est **pas déjà une écriture de prestataire** (aucun lien avec une transaction de compte de prestataire, `PROVIDER_LINK`) ? Si oui : refus `PROVIDER_RECEPTION_ALREADY_POSTED` (nom provisoire ; `details: { bankTransactionId, journalEntryId }` : l'écriture qui a déjà passé la réception), **rien n'est écrit**, le lot continue pour les autres propositions (`failed[]`, 200 : pattern *FailedProposal* du CLAUDE.md).
- Coût : une lecture neuve (`kesh-db`), un appel aux deux sites d'acceptation et un libellé (`frontend/src/lib/features/reconciliation/failed-proposal-label.ts`, quatre locales, et le relevé `EXPECTED_KEYS` à recompter). **La revue ne change pas** : une proposition de versement dont la réception est déjà passée s'affiche encore proposée, et l'utilisateur apprend le refus à l'acceptation, avec le numéro de l'écriture. C'est le point faible du remède A ; A' (ci-dessous) le corrige pour Stripe.
- Remède de l'utilisateur après refus (écrit au manuel) : l'écriture passée sur la réception est la fautive. Contre-passer cette écriture (la réception redevient `pending` et reprend la place du rattachement), accepter le versement, puis rattacher la réception à l'écriture du versement (*Rattacher à une écriture existante*). C'est la voie que le manuel écrit déjà.
- Faux positifs : une réception **sans rapport**, déjà passée, du montant exact et dans la fenêtre bloque le versement jusqu'à la contre-passation de cette écriture. Plus la fenêtre est courte, moins il y en a ; un montant récurrent (loyer, abonnement) y est exposé (Q2).

**A'. A, plus la signalisation dans la revue Stripe.** `already_posted_in_review` ajoute le cas « réception déjà passée » aux versements du compte de versement réglé : le versement passe « à examiner » sous *Déjà comptabilisée* (motif et lien vers l'écriture), sans être proposé. Coût supplémentaire : une lecture par page dans la revue, le même contrôle que l'acceptation par une seule fonction (symétrie du point 2 ci-dessus), un test d'égalité comme `s34_4_ac8_…`. **Pas pour PayPal ni Wise** (banque inconnue à la revue). Plus de code, un seul prestataire servi : à reprendre en issue si Guy le veut (Q3).

**B. Un signal sur la page générique** : une ligne `pending` dont le montant égale celui d'un versement ou retrait de prestataire en attente porte un avis « c'est probablement le versement … : acceptez le versement d'abord ». C'est la prévention à la saisie (« signaler un contact proche, jamais bloquer »), mais elle laisse le défaut possible, ajoute un avertissement à une page qui en porte déjà trois formes, touche `frontend` et `kesh-api` (lecture par page) et ne répond pas à l'attendu de l'issue (l'acceptation voit la réception). Écartée.

**C. Ne rien coder, écrire la limite** : refusée. La règle du 2026-12-04 (« les cas rares s'écrivent ») ne vaut que pour un cas qui **ne fausse ni les comptes ni les données** ; ici un montant est compté deux fois, et le manuel l'écrit déjà sans que le défaut cesse (l. 117).

**D. Rattacher d'office la réception à l'écriture du versement** (fusion) : interdit (« un appariement automatique propose, il ne crée jamais ») et irréalisable : l'écriture de la réception a déjà une contrepartie, qu'on ne choisit pas pour l'utilisateur.

**Recommandation : A.** C'est le plus simple qui tienne les comptes justes : un refus, deux sites, aucune écriture changée, aucune migration. A' est à décider (Q3), D est écartée.

## Décisions et questions

Rien n'est décidé. Ce qui suit est la **recommandation de l'agent de rédaction**, à confirmer.

- **D1 (proposée, à confirmer par Q1)** : remède A, un refus à l'acceptation.
- **D2 (proposée)** : la décision est une fonction unique (`kesh_reconciliation::provider_review`, pure, sans I/O, testable), appelée par l'acceptation ; elle reste appelable par la revue si A' est retenu.
- **D3 (proposée)** : la garde ne regarde que `accept_payout` et `accept_withdrawal` (les deux seuls sites qui débitent un compte bancaire) ; frais, règle et conversion ne changent pas.
- **D4 (proposée)** : critère de réception : compte bancaire **ordinaire** de compte du plan `L`, montant exactement `-t.amount`, même devise, rapprochée d'une écriture vivante qui n'est ni contre-passée ni une contre-passation ni un règlement, **sans lien avec une transaction de compte de prestataire** (sinon c'est l'écriture d'un autre versement du même montant : pas une double écriture de celui-ci), date de paiement à au plus `N` jours (Q2).
- **D5 (proposée)** : code d'erreur neuf `PROVIDER_RECEPTION_ALREADY_POSTED` (distinct de `PROVIDER_TRANSACTION_ALREADY_POSTED`, qui dit que la **transaction du prestataire** est déjà écrite) ; `409`/`failed[]` selon le pattern de la route ; ajout (`c`), mais un refus qu'une requête acceptée auparavant n'avait pas : ⚠️ aux notes de version, comme pour la 74-2.

**Questions au Project Lead** (à numéroter dans la réponse) :

1. **Le remède.** Retenez-vous que l'acceptation d'un versement (ou d'un retrait) soit **refusée** quand une réception du même montant est déjà passée aux livres sur le compte de destination, plutôt que de laisser Kesh écrire une seconde fois ? Elle se corrige alors en contre-passant l'écriture de la réception, puis en acceptant le versement, puis en rattachant la réception.
2. **La fenêtre de dates.** Une réception arrive en général un à trois jours après le versement. Je propose **cinq jours** de part et d'autre (la valeur de la correction des virements Wise, #1660). Une réception sans rapport du même montant dans cet intervalle bloquerait le versement : acceptez-vous ce risque, ou préférez-vous une fenêtre plus courte, ou aucune ?
3. **Faut-il aussi signaler le cas dans la revue Stripe** (le versement passe « à examiner », au lieu d'être proposé puis refusé), sachant que PayPal et Wise ne le peuvent pas faute de banque connue à la revue, et que cela ajoute une lecture par page ?
4. **Votre usage.** Avez-vous des comptes Stripe, PayPal ou Wise dans vos livres ? *(Je n'ai rien lu de la production : `~/kesh/` est en lecture seule et l'API de production n'a pas été interrogée.)* Si oui, un versement a-t-il été compté deux fois : le cas serait alors réel, donc P1 selon l'issue.
5. **Le texte du refus.** Texte proposé : « La réception de ce versement est déjà comptabilisée par l'écriture n° N : l'accepter la compterait deux fois. Contre-passez cette écriture, acceptez le versement, puis rattachez la réception à l'écriture du versement. » À arrêter.

## Critères d'acceptation (proposés, sous réserve des réponses)

1. **Le défaut, rouge sur `main`.** Versement Stripe de 100.00 sur un compte de versement `L` ; réception `+100.00` sur ce compte, **comptabilisée par une écriture `D banque / C produit`** (contrepartie non prestataire) ; acceptation du versement : **refusée** `PROVIDER_RECEPTION_ALREADY_POSTED`, `details` nomme la réception et l'écriture, **aucune écriture** n'est créée, le versement reste `pending`.
2. **Retrait PayPal**, même scénario, même refus ; la contrepartie bancaire choisie à l'acceptation est celle que la réception a déjà débitée.
3. **Lot.** Un lot de deux propositions dont l'une est refusée accepte l'autre : 200, `accepted` d'un côté, `failed` de l'autre, identifiants métier (jamais un index).
4. **Réception non comptabilisée** (`pending`) : l'acceptation écrit comme aujourd'hui ; l'utilisateur rattache ensuite la réception à l'écriture du versement.
5. **Réception hors fenêtre, d'un autre montant, d'une autre devise, sur un autre compte du plan** : l'acceptation écrit comme aujourd'hui (angle mort du manuel, l. 112-119, repris).
6. **Réception d'un autre versement du même montant** (déjà rapprochée d'une écriture de prestataire) : ne bloque pas.
7. **Contrepartie = solde du prestataire** (cas déjà couvert par la 0.20.0) : refus `PROVIDER_TRANSACTION_ALREADY_POSTED` **inchangé** ; ce code garde la priorité sur le neuf (ordre des gardes écrit et testé).
8. **Écriture de réception contre-passée** : la réception redevient `pending`, l'acceptation écrit ; le chemin de remède du manuel est joué de bout en bout (test e2e).
9. **Une seule règle.** Revue et acceptation (si A') appellent la même fonction ; un test d'égalité les compare.
10. **Manuel** : § T5. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord : chaque correctif est précédé de son test qui échoue sur `main`, commité rouge.*

- **T0. Reprise et recoupement.** Rebaser `story/96-2-…` sur l'epic. **Signaler à l'agent du contributeur (Epics 81 à 88, TVA) la modification de `provider_accept.rs` avant le développement** : sa liste de fichiers communs le nomme (Q3 du fichier d'epic). Attendre son avis avant la fiche validée (§ *Communication* : une attente ne bloque pas le travail).
- **T1. Tests rouges.** `crates/kesh-api/tests/` (un e2e dans le patron de `reconciliation_versement_deja_passe_e2e.rs` et de `stripe_reconciliation_e2e.rs`) : AC 1 à 8. Un test de la garde seule dans `kesh-db` (la requête) et un test pur de la décision (`kesh-reconciliation`). **Test de preuve de la vérification préalable** : une écriture `D banque / C solde du prestataire` rapprochée de la réception est **déjà** refusée (AC 7), pour fixer ce qui ne bouge pas.
- **T2. Correctif.** La lecture (`kesh-db`, `reconciliation_link.rs` ou `repositories/provider_review.rs`), sa décision pure, l'appel aux deux sites, le code d'erreur et son rendu (`kesh-api` `errors.rs` et `provider_accept.rs`) ; **EXPLAIN** de la lecture sur une base peuplée (index du point 6) ; quatre catalogues i18n et `failed-proposal-label.ts` (le libellé ; `EXPECTED_KEYS` recompté par le relevé `grep -oE 'error_code: "[A-Z_]+"'`, code écrit littéralement).
- **T3. Propagation.** Greper le symptôme : `PROVIDER_TRANSACTION_ALREADY_POSTED`, `ordre inverse`, `la revue ne la voit pas`, `already_posted` dans le code, les fiches, `docs/api-external.md`, les quatre locales et les manuels.
- **T4. Contrat de l'API** : `docs/api-external.md` : le code neuf, ses `details`, et la forme `failed[]` des routes `POST /stripe/accept`, `/paypal/accept`, `/wise/accept`.
- **T5. Manuel** (« toute règle visible s'écrit au manuel », décision de Guy du 2026-12-01) : `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` (l. 117 : réécrire la puce « ordre inverse » : ce que Kesh refuse désormais et ce qu'il laisse passer), et les chapitres des comptes Stripe, PayPal et Wise (références `sec:compte-stripe`, `sec:comptes-paypal`, `sec:comptes-wise`) : chaque règle visible :
  - le refus (quel versement, quel retrait ; quel message ; **rien n'est écrit**) et ce qui le déclenche (réception comptabilisée sur le compte de destination, même montant, même devise, fenêtre de `N` jours, écriture non contre-passée) ;
  - le remède, étape par étape (contre-passer l'écriture de la réception, accepter le versement, rattacher la réception) ;
  - le faux positif (une recette sans rapport du même montant dans la fenêtre) et sa sortie ;
  - ce qui n'est pas refusé : autre montant, autre devise, autre compte du plan, hors fenêtre, **deux gestes simultanés** (PayPal et Wise ne verrouillent pas le compte de la banque, L5 de la 74-2) ;
  - qui peut faire quoi (droits inchangés) ; le comportement des autres propositions du lot ;
  - le cas déjà couvert (écriture dont la contrepartie est le solde du prestataire) : refus inchangé.
  PDF **aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour la passe de revue ; DE/IT/EN plus tard ; aucun PDF commité dans la branche.
- **T6. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story.
- **T7. Gates.** Gate ciblé entre deux passes (`fmt`, `clippy`, `nextest -E 'binary(<le binaire touché>)'`) ; **gate complet** avant tout push (le patch touche un repository de `kesh-db` : exception du CLAUDE.md) ; E2E complet au dernier commit de code ; recette visuelle : **une capture** du refus dans les *Échecs partiels* de la revue du prestataire (un état d'écran touché), prise sur une base de démonstration, thème clair, hors dépôt (`kesh-gate-logs/`).
- **T8. Validation** de la fiche et revue de code (*Review Iteration Rule*) : chaque prompt nomme le manuel, PDF compris, et exige la liste des axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> ⚠️ **Comptes de prestataire : un versement ou un retrait dont la réception est déjà comptabilisée n'est plus écrit une seconde fois** ([#1850](https://github.com/guycorbaz/kesh/issues/1850)). L'acceptation d'un versement Stripe ou d'un retrait PayPal est **refusée** (`PROVIDER_RECEPTION_ALREADY_POSTED`, dans les échecs partiels) quand la réception du même montant, sur le compte de destination, est déjà comptabilisée par une autre écriture que celle d'un versement de prestataire ; rien n'est écrit. Contre-passez l'écriture de la réception, acceptez le versement, puis rattachez la réception à l'écriture du versement. Les versements déjà comptés deux fois avec une version précédente ne sont pas corrigés par cette release : une écriture en double se contre-passe.

*Aucune migration attendue (à confirmer au plan d'exécution) ; un code d'erreur neuf.*

## Angles morts assumés (cas rares écrits, non codés)

- **Deux gestes simultanés** (acceptation du retrait PayPal ou du virement Wise et écriture de leur réception, dans deux onglets) : ces acceptations ne prennent pas le verrou du compte de la banque ; la garde ne ferme que le cas séquentiel. Déjà écrit par la 74-2 (L5) ; une écriture se contre-passe.
- **Versements déjà comptés deux fois** avant cette version : non corrigés par Kesh (contre-passation, au manuel).
- **Réception d'un autre montant** (frais prélevés à la réception, arrondi), d'une **autre devise** ou sur un **autre compte du plan** : non reconnue, comme l'ordre direct de la 74-2.
- **Versement Wise vers une banque** (autre que le virement entre deux comptes Wise) : le contrôle ne couvre que `accept_payout` et `accept_withdrawal` ; à confirmer à la lecture du dev que Wise n'a pas de site équivalent (`grep write_provider_entry`, quatre appels relevés).
- **Faux positif** d'une recette sans rapport : la sortie est la contre-passation de cette écriture (au manuel).

## Fichiers touchés (prévus)

Production : `crates/kesh-api/src/routes/provider_accept.rs` (`accept_withdrawal`, garde commune) et `crates/kesh-api/src/routes/stripe.rs` (`accept_payout`) — **recoupent la liste de fichiers communs du contributeur (Epics 81 à 88, TVA) : à signaler avant le développement** ; `crates/kesh-api/src/errors.rs` ; `crates/kesh-db/src/repositories/reconciliation_link.rs` ou `provider_review.rs` (la lecture) ; `crates/kesh-reconciliation/src/provider_review.rs` (la décision pure) ; catalogues i18n des quatre locales ; `frontend/src/lib/features/reconciliation/failed-proposal-label.ts` (et son test) ; `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` et les chapitres des prestataires. Lecture seule : `crates/kesh-reconciliation/src/stripe.rs`. **Modules de production : `kesh-db`, `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, frontend réconciliation (le libellé)** : cinq, **à la borne de la règle de splitting** (« plus de cinq » découpe). Si A' est retenu, la revue (`kesh-api` `stripe.rs`, page) s'ajoute sans module neuf ; si le plan d'exécution exige un index, c'est une migration et la fiche se rouvre.

## Questions au Project Lead

Voir § *Décisions et questions* (Q1 à Q5). **Q1 est bloquante pour le développement** ; Q2 et Q3 règlent le périmètre ; Q4 peut changer la priorité (P1).

## Change Log

- 2026-12-07 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted`, sans code. Défaut vérifié présent sur la branche mais **plus étroit que l'issue** (le cas « contrepartie = solde du prestataire » est déjà refusé depuis la 0.20.0) ; remède A recommandé, A', B, C, D comparés ; questions Q1 à Q5 au Project Lead. Dépend de l'avis de l'agent du contributeur (`provider_accept.rs`). Validation à lancer après réponse de Guy.
