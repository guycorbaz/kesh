# Story 96-2-versement-prestataire-ecrit-deux-fois : la revue d'un prestataire signale, d'une ligne bleue, qu'un montant identique est déjà comptabilisé

Status: drafted

*Fiche réécrite le 2026-12-08 (agent de rédaction, Opus 5.5, pour l'orchestrateur) après la décision de Guy du 2026-12-08, qui remplace celle du 2026-12-07. Workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (la story se développera sur `story/96-2-versement-prestataire-ecrit-deux-fois`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1850 (P2, `bug`, milestone v0.26.0)**. Ex-89-3. Modèle de forme : `96-1-lot-reglement-arrondi.md`.*

**Décision de Guy du 2026-12-08 : « ok pour la version de Beat »** : des signaux gradués (bleu, jaune, orange, rouge) au lieu d'un refus fondé sur le montant. La décision du 2026-12-07 (refuser l'acceptation si une réception du même montant est comptabilisée à cinq jours près) est **retirée**. Cette fiche ne livre que ce qui ferme #1850 : le **bleu**, dans la revue des prestataires. Les autres niveaux relèvent d'autres écrans et vont en § *Suites proposées*, sous forme d'issues prêtes à ouvrir.

## Story

En tant que comptable qui reçoit ses versements Stripe, ses retraits PayPal ou ses virements Wise sur son compte bancaire, je veux que **la revue de mon prestataire me dise, sur la ligne de la proposition, qu'un montant identique est déjà comptabilisé sur un autre compte bancaire à quelques jours près**, pour que je voie le risque de compter deux fois la même entrée d'argent **avant** d'accepter, et que je sache quelle écriture le cause.

## Qui est touché

Établi au code, par lecture (T1 écrit les tests).

**Les gestes qui produisent le défaut** (tous nécessaires) :

1. Un compte **Stripe, PayPal ou Wise** est tenu dans Kesh (depuis la **v0.20.0**) ; une proposition qui **débite un compte bancaire ordinaire** y est `pending` : le versement Stripe (`accept_payout`, `crates/kesh-api/src/routes/stripe.rs:377`), le retrait PayPal (`accept_withdrawal`, `provider_accept.rs:1985`), ou une règle dont la contrepartie est une banque (`accept_rule`, `provider_accept.rs:1856`, le chemin d'un virement Wise vers une banque).
2. Sa **réception** arrive par l'import bancaire ordinaire (CAMT) et l'utilisateur la **comptabilise par la réconciliation générique avant** d'accepter la proposition. La garde de la 74-2 (#1596, v0.24.0) ne joue que dans l'**autre** ordre.
3. L'écriture de la réception **ne touche pas le compte du plan du solde du prestataire** (`D banque / C produit`, `D banque / C compte d'attente`). Quand elle le touche, la revue la voit déjà : **ce cas est couvert depuis la 0.20.0 et n'est pas le défaut.**
4. L'utilisateur accepte la proposition : elle écrit `D banque / C solde du prestataire`, la banque est débitée deux fois pour une seule entrée d'argent.

**Qui.** Les utilisateurs de comptes de prestataire (le contributeur ; Guy n'utilise aucun prestataire, réponse du 2026-12-08 : Q1). **Gravité.** Fausse les livres sur une suite de gestes précise : P2, à requalifier P1 si un cas réel se présente. **Après coup**, Stripe seul a un contrôle de fin de période (`GAP_PAYOUT_WITHOUT_RECEIPT`, `crates/kesh-reconciliation/src/stripe.rs:99`) ; PayPal et Wise n'en ont aucun équivalent (`grep GAP_` de `kesh-reconciliation/src/{paypal,wise}.rs`).

## Ce qui existe déjà, par niveau (lu au code de la branche, 2026-12-08)

Une issue déjà couverte ne se recode pas ; **rien de ce tableau n'est refait par cette story**.

| Niveau | Ce qui existe | Ce qui manque |
|---|---|---|
| **Bleu** : montant identique déjà comptabilisé, quelques jours près | Sur la page de réconciliation générique, l'avertissement « semble déjà comptabilisée » (Story 34-4, #828 : `count_already_booked_for_page`, `reconciliation_link.rs:~1380` ; texte `frontend/src/lib/features/reconciliation/already-booked.ts`) : il compte les écritures **non rapprochées** du compte de la banque de même montant, mais **demande une confirmation** (donc plus qu'un bleu, voir Q2). Côté prestataire : rien. `already_posted_in_review` (`provider_accept.rs:350`) et `rejudge_writing` (`:1236`) ne regardent que le **compte du plan du prestataire** | **Dans la revue d'un prestataire, aucun signal quand la réception est déjà passée par la réconciliation générique** sur un autre compte (le défaut de #1850). **C'est ce que livre cette story.** |
| **Jaune** : même montant et même client | rien | tout (encaissements : § *Suites proposées*, S1) |
| **Orange** : + mêmes références de paiement | rien ; `reference` est lue à l'import (`kesh-import/src/types.rs:65`) et sert à la clé de doublon d'import, non à un rapprochement avec un client | tout (S2) |
| **Rouge** : même identifiant bancaire | (a) **Import d'un prestataire** : doublon jugé par identifiant et sens (`existing_transactions_by_ids`, `bank_transactions.rs:152`, appelé par `provider_imports.rs:678`), sans confirmation possible. (b) **Import CAMT** : `<AcctSvcrRef>` lu dans `transaction_id` (`kesh-import/src/camt053/mod.rs:579-601`), mais le doublon se juge sur la clé `(date, montant, référence ou end-to-end ou transaction_id, compte)` (`kesh-core/src/bank_imports.rs:326-347`), avec la repasse permise par `confirmDuplicateLines=import`. (c) **Une même transaction** ne se rapproche pas deux fois : `RECONCILIATION_ALREADY_RECONCILED` (`reconciliation.rs:1355`), verrou et `version`. (d) **74-2** (#1596) : `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (`refuse_if_posted_by_provider`, `reconciliation_link.rs:1249`, appelé à `reconciliation.rs:5610` et `:6125` et par le lot `:2226`). (e) **Prestataire** : une transaction nommée par une écriture vivante est refusée à l'acceptation, `PROVIDER_TRANSACTION_ALREADY_POSTED` (`provider_review.rs:109`, `first_naming_entry:1064`, `find_posted_elsewhere:1146`), et la revue la classe « déjà comptabilisée » (`REVIEW_ALREADY_POSTED`) | Un **refus par `AcctSvcrRef`** sur le relevé générique : deux lignes de même identifiant, importées malgré l'avertissement, s'écrivent toutes deux (S3). **Ne ferme pas #1850** : le versement Stripe et sa réception ont deux identifiants différents (celui du prestataire, celui de la banque) ; aucun identifiant commun ne les relie |

**Conséquence pour #1850** : le rouge ne peut pas fermer ce défaut, parce que rien ne relie les deux identifiants ; seul le **bleu** (même montant, autre compte, quelques jours) le voit. C'est pourquoi la 96-2 se limite au bleu.

## Ce qui se lit au code

1. **Les gestes qui écrivent** passent par `write_provider_entry` (`provider_accept.rs:1513`), appelé quatre fois : frais (`:1826`), règle (`:1910`), retrait PayPal (`:2007`), versement Stripe (`stripe.rs:466`). **Cette story n'y touche pas** : le bleu n'écrit ni ne refuse rien.
2. **La revue** charge ses données dans `provider_accept.rs` (`already_posted_in_review` `:350`, appelée `:317` ; champs de `ReviewInput`, `provider_review.rs:281`) ; Stripe la sert (`stripe.rs:221`), PayPal et Wise de même. Le bleu se calcule **à cet endroit**, par page, comme `already_posted`.
3. **Le critère de la lecture** (celui de la fiche précédente, conservé parce qu'il a passé deux validations) : une proposition qui **débite** la banque (`t.amount < 0` sur le solde du prestataire), de contrepartie `L` (compte du plan d'une banque) ; il existe une transaction `R` qui (a) est sur **un compte bancaire autre que celui de `t`** dont le compte du plan est `L` ; (b) a pour montant `-t.amount`, même devise ; (c) a une date comptable (`booking_date`) à **cinq jours au plus** de celle de `t` (l'index borne cette colonne : `idx_bank_transactions_company_account_date`, `20260504000001_bank_imports.sql:86`) ; (d) est rapprochée d'une écriture **vivante** (ni contre-passée, ni contre-passation) ; (e) est **la seule transaction liée à cette écriture** (exclut d'elle-même un autre versement du même montant, lié à son côté prestataire et à sa réception, et un virement entre deux comptes ordinaires rapproché des deux côtés). **Aucune exclusion de règlement** : une réception qui a réglé une facture compte aussi. Le texte `ENTRY_NOT_REVERSED_NOR_SETTLEMENT` (`reconciliation_link.rs:1001`) n'est pas réutilisé.
4. **Lecture par page** (une par compte bancaire de la revue, `company_id` filtré sur `bank_transactions`, `bank_accounts` et `journal_entries`), non verrouillante, dans la transaction de lecture de la revue ; elle rend, par identifiant de transaction proposée, **la première** réception (date la plus proche, puis identifiant) : `bankTransactionId`, `journalEntryId`, `entryNumber`, `bookingDate`, `bankAccountId`, `bankAccountLabel`. Aucun verrou : pas d'interblocage neuf.
5. **`bankAccountLabel`** = `bank_name`, suivi de « — » et de `description` quand elle existe (`bank_account.rs:352-361`) ; `bookingDate` est une date ISO, l'écran la met au format suisse.
6. **Aucune migration attendue** (EXPLAIN de la lecture à confirmer, T2 ; sinon release `b`).

## Décisions

**Décidé par Guy**
- **D1 (2026-12-08)** : des signaux gradués, couleurs à sens fixe, statut affiché par une pastille : bleu (information, non bloquante, sans confirmation, une ligne), jaune, orange, rouge, tels que décrits par la décision. Ces niveaux sont fixés ; la décision du 2026-12-07 (refus à l'acceptation) est retirée.
- **D2 (2026-12-08)** : le bleu vaut « à quelques jours près (5 jours par exemple) » ; le jaune ne s'applique pas aux versements de prestataire (ils regroupent plusieurs clients).

**Choisi par l'agent de rédaction (à confirmer à la validation)**
- **C1** : la 96-2 ne livre que le bleu. Le jaune et l'orange relèvent des encaissements ; le rouge (identifiant bancaire) est déjà en partie là (voir le tableau) et ne ferme pas #1850.
- **C2** : le bleu se pose **dans la revue**, sur la ligne de la proposition, **et nulle part ailleurs** : l'acceptation n'écrit rien de plus et ne répond rien de plus (aucun refus, aucune confirmation). Une seule lecture, aucun module de décision à part.
- **C3** : **cinq jours** pour le bleu, sur la date comptable ; une constante unique, nommée, lue par la lecture.
- **C4** : le critère (a) à (e) est conservé, parce qu'il évite le bruit le plus évident (un autre versement déjà rattaché, un virement interne) : des faux positifs que le bleu ne doit pas montrer.
- **C5** : la ligne bleue porte **un texte et une pastille bleue** ; la pastille est un petit composant du frontend `provider` (aucun composant `badge` n'existe sous `frontend/src/lib/components/ui`), à nommer pour que les trois autres niveaux le reprennent plus tard.
- **C6** : le signal est un **champ additif de la réponse de la revue** (une table `sameAmountReceived`, identifiant de transaction proposée vers son résumé) : `c`, sans ⚠️.
- **C7** : P2 gardée, sauf si l'agent du contributeur signale un cas réel (Q1).

**Ce que le bleu laisse possible, dit franchement** : **rien n'empêche d'accepter**. Si l'utilisateur ne lit pas la ligne ou passe outre, la banque est débitée deux fois, et l'erreur se corrige par une écriture (contre-passation). Le contrôle de fin de période `GAP_PAYOUT_WITHOUT_RECEIPT` ne couvre que Stripe, après coup. Cette fiche **ne ferme pas** le risque, elle le rend visible ; c'est le compromis de la décision de Guy (un refus fondé sur le seul montant bloquait des recettes sans rapport).

**Texte de la ligne bleue** (arrêté, court, il n'affirme que ce que Kesh sait ; `{ $amount }` = montant au format suisse, `{ $date }` = `bookingDate` au format suisse, `{ $account }` = `bankAccountLabel`, `{ $entry }` = `entryNumber`) :

> FR : Un montant identique ({ $amount }), du { $date }, est déjà comptabilisé sur { $account } (écriture n° { $entry }). Vérifiez qu'il ne s'agit pas de cette opération avant de l'accepter.
> DE : Ein gleicher Betrag ({ $amount }) vom { $date } ist bereits auf { $account } verbucht (Buchung Nr. { $entry }). Prüfen Sie vor dem Akzeptieren, dass es sich nicht um diesen Vorgang handelt.
> IT : Un importo identico ({ $amount }), del { $date }, è già contabilizzato su { $account } (scrittura n. { $entry }). Verificate che non si tratti di questa operazione prima di accettarla.
> EN : An identical amount ({ $amount }) dated { $date } is already booked on { $account } (entry no. { $entry }). Check that it is not this transaction before accepting it.

Clé : `provider-review-same-amount-received`, écrite en toutes lettres (le client reçoit des messages sans sélecteur Fluent, `crates/kesh-i18n/src/loader.rs`).

## Critères d'acceptation

1. **Le défaut, rouge sur `main`** : versement Stripe de 100.00 proposé, réception `+100.00` comptabilisée `D banque / C produit` sur un autre compte, à trois jours : la revue porte `sameAmountReceived` pour cette proposition, avec les six champs ; l'écran affiche la ligne bleue et sa pastille.
2. **Non bloquant** : la proposition reste acceptable ; l'acceptation écrit comme avant (aucun refus, aucune confirmation, aucun code d'erreur neuf).
3. **Réception qui a réglé une facture client** (règlement simple, règlement groupé) : le bleu s'affiche.
4. **Retrait PayPal** et **règle Wise vers une banque** : le bleu s'affiche ; **règle vers une charge** et **règle qui crédite la banque** (`t.amount > 0`) : pas de bleu.
5. **Compte de versement Stripe = compte Wise** : réception Wise passée `D Wise / C produit` : le bleu s'affiche.
6. **Pas de bleu** : virement entre deux comptes ordinaires rapproché des deux côtés ; écriture d'un autre versement du même montant (deux liens) ; réception `pending` (non comptabilisée) ; autre montant, autre devise, autre compte du plan ; écriture contre-passée ou contre-passation ; **réception d'une autre société** (même montant, mêmes dates).
7. **Bornes** : `-6`, `-5`, `+5`, `+6` jours : bleu à `-5` et `+5`, pas de bleu à `-6` et `+6`.
8. **Deux réceptions candidates** : la plus proche par date, puis la plus petite par identifiant.
9. **Contrepartie = solde du prestataire** : inchangé (la revue la classe « déjà comptabilisée », l'acceptation refuse `PROVIDER_TRANSACTION_ALREADY_POSTED`) ; **pas de bleu** pour elle.
10. **Le bleu disparaît avec sa cause** (e2e, utilisateur Comptable) : bleu visible, *annuler le rapprochement* de la réception (page de l'import bancaire, ou page Wise pour un compte Wise), la revue ne porte plus le bleu ; acceptation ; rattachement de la réception à l'écriture du prestataire.
11. **Mutations nommées, chacune rougit** : signe (`R.amount = t.amount`) ; devise ; fenêtre (6 au lieu de 5, ou 4) ; **date de valeur au lieu de la date comptable** (test où les deux diffèrent) ; lien unique (e) retiré ; écriture vivante (d) retirée ; `t.amount < 0` retiré ; **`company_id` retiré de l'une des trois tables** ; tri de la première candidate inversé.
12. **Lecture par page** : une seule lecture par compte bancaire, plan d'exécution (EXPLAIN) sans balayage de table ; test de charge de 500 propositions, durée comparée à celle de `posted_elsewhere_for_page` (mesurée, non supposée).
13. **Manuel** : § T5. **Contrat de l'API** : § T4. **Recette visuelle** : § T7. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges.*

- **T0.** Rebaser `story/96-2-…` sur l'epic. **Signaler à l'agent du contributeur (Epics 81 à 88) que `provider_accept.rs` sera touché** (revue seulement, `write_provider_entry` intact) ; `stripe.rs` n'est touché que pour servir le champ de la revue, à confirmer à la lecture ; le second arrivé résout.
- **T1. Tests rouges.** Test de la lecture dans `kesh-db` (bornes, signe, devise, lien unique, écriture vivante, société, tri) ; e2e dans `crates/kesh-api/tests/` (patrons de `reconciliation_versement_deja_passe_e2e.rs` et `stripe_reconciliation_e2e.rs`) : AC 1 à 10 sur les trois prestataires ; Vitest de la ligne bleue et de la pastille ; AC 11 par mutations nommées. L'AC 9 prouve que l'existant ne bouge pas.
- **T2. Code.** La lecture par page (`kesh-db`, `reconciliation_link.rs`, à côté de `posted_elsewhere_for_page`) ; son appel dans le chargement de la revue (`provider_accept.rs`) et le champ `sameAmountReceived` de la réponse (**ou** `ReviewInput`/`Review` de `kesh-reconciliation` si le champ doit y passer : un module de plus) ; quatre catalogues i18n ; le composant pastille et la ligne dans `frontend/src/lib/features/provider` (`ProviderReviewPage.svelte`, `provider-review.types.ts`, `provider-labels.ts`) ; EXPLAIN de la lecture ; **décomptes i18n** (`sitesTotal` de `i18n-keys.test.ts`, gardes de décompte de clés) : à relever par le gate, non additionnés. **Ne pas toucher** `write_provider_entry`, `rejudge_writing`, `errors.rs`.
- **T3. Propagation.** Greper `ordre inverse`, `la revue ne la voit pas`, `already_posted`, `jamais` et `deux fois` dans les chapitres de réconciliation et d'import, et **`docs/api-external.md` l. 974** (« l'ordre inverse… que la revue du prestataire ne voit pas ») : tout ce qui promet que la revue voit ou que Kesh empêche le doublon se corrige. **Promesse fausse déjà relevée, à retirer dans cette story (règle du 2026-12-05, sans issue)** : `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex:635`, « La réception n'est \textbf{jamais} comptée deux fois~: ne passez pas d'autre écriture pour elle ». Phrase de remplacement, qui ne promet que ce que fait le code : « La revue signale d'une ligne bleue qu'un montant identique est déjà comptabilisé sur un autre compte ; elle ne l'empêche pas : ne passez pas d'autre écriture pour la réception, rattachez-la. » Les lignes `:447` et `:639` (« jamais une règle qui l'écrirait une seconde fois ») restent vraies pour la règle de rapprochement ; les relire.
- **T4. Contrat de l'API** : `docs/api-external.md` : le champ additif `sameAmountReceived` (six champs) de la revue des trois prestataires ; correction de la l. 974 ; aucune erreur neuve, aucune route neuve.
- **T5. Manuel** (tâche « manuel » de CLAUDE.md : **chaque règle visible**, à lister et à cocher en validation). Il n'existe pas de chapitres Stripe, PayPal ni Wise : ces règles vivent dans `import-bancaire.tex` et `reconciliation-bancaire.tex` (§ *Écrite une seule fois*, `:447` ; écarts Stripe `:627-639` ; l. 117). Les règles à écrire :
  1. la **ligne bleue** existe, dans la revue de Stripe, PayPal et Wise, pour une proposition qui **débite une banque** ;
  2. **quand elle s'affiche** : un montant identique (même devise, sens contraire) est comptabilisé sur un **autre compte bancaire lié au même compte du plan**, à **cinq jours au plus** (date comptable), rapproché d'une écriture non contre-passée **qui n'est liée à aucune autre transaction** ;
  3. **elle ne bloque rien, ne demande aucune confirmation** : c'est une information ; l'utilisateur peut accepter ;
  4. **ce qu'elle ne voit pas** : un autre montant, une autre devise, un autre compte du plan, au-delà de cinq jours, une réception non comptabilisée, une écriture saisie au journal sans transaction rapprochée ; une proposition qui crédite la banque ;
  5. **ce qu'elle ne prouve pas** : un montant identique n'est pas la même opération (une recette sans rapport, du même montant, la déclenche aussi) ;
  6. **la sortie** quand c'est la même entrée d'argent : annuler le rapprochement de la réception (page de l'import bancaire ; page Wise pour un compte Wise), accepter la proposition, puis rattacher la réception à l'écriture du prestataire (*Rattacher à une écriture existante*) ; l'annulation est refusée dans un exercice clôturé ou une période verrouillée (un administrateur rouvre l'exercice) ;
  7. **ce qui reste refusé** (inchangé) : une transaction déjà nommée par une écriture du prestataire ; la réception d'un versement dont l'écriture est déjà passée par la revue (74-2).

  Le manuel **ne décrit que le bleu** : il n'écrit ni jaune, ni orange, ni rouge nouveaux (une promesse fausse se retire, une promesse future ne s'écrit pas). PDF régénérés à la release, jamais commités dans la branche de story.
- **T6. Notes de version** (ci-dessous). **T7. Gates** : ciblé entre deux passes ; gate complet avant tout push (repository `kesh-db`) ; Vitest ; E2E complet ; **recette visuelle** : captures de la ligne bleue dans la revue de Stripe, de PayPal et de Wise, d'une proposition sans bleu, et de l'état après annulation du rapprochement, sur la base de démonstration, thème clair, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue de code. **T8. Validation** et revue de code (*Review Iteration Rule*) : **boucle de validation neuve** (contenu neuf décidé par Guy, Change Log), prompts qui nomment le manuel, PDF compris.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Comptes de prestataire : la revue signale un montant identique déjà comptabilisé** ([#1850](https://github.com/guycorbaz/kesh/issues/1850)). Quand une proposition de Stripe, de PayPal ou de Wise débite une banque et qu'un montant identique est déjà comptabilisé sur un autre compte bancaire à cinq jours près (rapproché d'une écriture qui ne sert qu'à lui), la ligne de la proposition porte une indication bleue avec la date, le compte et le numéro d'écriture. L'indication ne bloque rien et ne demande pas de confirmation ; un montant identique n'est pas forcément la même opération. Si c'est la même entrée d'argent, annulez le rapprochement de la réception, acceptez la proposition, puis rattachez la réception à l'écriture du prestataire. Les versements déjà comptés deux fois ne sont pas corrigés : une écriture en double se contre-passe.

*Aucune migration attendue (à confirmer par EXPLAIN). Un champ additif dans la réponse de la revue, aucun code d'erreur neuf, aucune rupture : `c`, sans ⚠️.*

## Suites proposées

Issues **à ouvrir par l'orchestrateur** (rien n'est ouvert par cette fiche ; vérifier d'abord, `--state all`, qu'aucune ne couvre déjà le sujet, comme l'exige CLAUDE.md ; une issue par problème, 5 s au moins entre deux créations). Labels : `enhancement`, `triage` ; priorité et milestone décidés par le Project Lead. Elles reprennent la **gradation de Guy** (D1) : couleurs à sens fixe, pastille, jamais de refus fondé sur le montant.

**S1. Titre** : `Encaissement : signaler en jaune un montant identique déjà comptabilisé pour le même client`
> Quand on enregistre l'encaissement d'un client (règlement d'une facture, rapprochement d'une réception avec une facture, vente d'un prestataire), signaler **en jaune** (indication, non bloquante, sans confirmation, une ligne, pastille jaune) qu'une écriture du **même montant** et du **même client** est déjà comptabilisée. Ne s'applique pas aux versements de prestataire (ils regroupent plusieurs clients). Ne refuse rien. Dépend de la 96-2 pour la pastille et le patron de la ligne. Écrans à relever à la fiche : règlement d'une facture (`POST /invoices/{id}/settlements`), rapprochement générique (« Accepter », « Rattacher à un règlement »), revue de vente d'un prestataire. À trancher à la fiche : la fenêtre de dates ; le sort de l'avertissement actuel de la Story 34-4 (voir S4). Manuel : chaque règle visible.

**S2. Titre** : `Encaissement : demander confirmation (orange) quand montant, client et références de paiement coïncident`
> **Orange** (question, confirmation demandée, **sans refus**) quand une écriture du même montant, du même client **et** de mêmes références de paiement (référence QR ou SCOR) est déjà comptabilisée. Une facture réglée en deux acomptes porte deux fois la même référence : l'utilisateur confirme, Kesh n'interdit rien. **Ne se refusent pas, et reçoivent au plus cette question** : un éclatement, un règlement groupé, l'annulation du rapprochement ; un remboursement, partiel ou complet, qui reprend la même référence. **Une référence de remplacement est ignorée** : vide, `NOTPROVIDED`, référence de lot commune à plusieurs lignes. Dépend de S1 pour la comparaison « même client ». Manuel : la liste des références ignorées.

**S3. Titre** : `Relevé bancaire : refuser en rouge une transaction déjà comptabilisée sous le même identifiant de la banque`
> **Rouge** (refus) : la même transaction bancaire, reconnue par l'identifiant unique de la banque **pour ce compte** (`AcctSvcrRef` d'un relevé CAMT, stocké dans `bank_transactions.transaction_id`) ou par l'identifiant de l'opération du prestataire, ne se comptabilise ni ne se rapproche une seconde fois. Aujourd'hui le doublon d'import se juge sur la clé `(date, montant, référence ou end-to-end ou transaction_id, compte)` (`kesh-core/src/bank_imports.rs:326-347`) et une repasse (`confirmDuplicateLines=import`) crée deux lignes de même identifiant qui s'écrivent toutes deux. À livrer : le refus à la comptabilisation de la seconde ligne de même identifiant (index `idx_bank_transactions_account_txid` à confirmer pour le prestataire). **Ne se refusent pas, au plus la question orange (S2)** : un éclatement, un règlement groupé, l'annulation d'un rapprochement ; un remboursement qui reprend la même référence (son identifiant diffère). Une transaction dont l'identifiant est un identifiant de remplacement (vide, `NOTPROVIDED`, commun à plusieurs lignes) est ignorée. Le cas de la Story 74-2 (`RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`) en fait déjà partie et ne se recode pas. Contrat de l'API : un refus neuf, `b` ou `c` à décider (§ *Versions de l'API*). Manuel : chaque règle visible.

**S4. Titre** : `Réconciliation : aligner l'avertissement « déjà comptabilisée » sur les quatre niveaux (couleur, pastille)`
> L'avertissement de la Story 34-4 (`frontend/src/lib/features/reconciliation/already-booked.ts`) **demande une confirmation** pour un **seul** montant identique (une écriture non rapprochée du compte de la banque). Dans la gradation décidée le 2026-12-08, le montant seul est un **bleu** non bloquant. **La confirmation reste** (décision de Guy du 2026-12-08, Q2) : elle protège d'une double écriture. L'issue ne porte que sur la présentation : la pastille et les couleurs à sens fixe. Ne touche pas au refus de la 74-2 (rouge).

## Angles morts assumés (cas rares écrits, non codés)

- **Rien n'empêche d'accepter** (voir § *Décisions*) : le bleu est une information, la double écriture reste possible si on passe outre.
- **Acceptation d'un lot** : aucun bleu à l'acceptation, seulement dans la revue ; une requête qui n'est pas passée par la revue n'est pas signalée.
- **Deux gestes simultanés** : le bleu est lu à l'ouverture de la revue ; une réception comptabilisée ensuite n'y paraît qu'au rechargement.
- **Paiement par carte Wise** (`accept_card_group`, `wise.rs:1159`) : débite une charge, non une banque ; hors bleu.
- **Écriture saisie au journal sans transaction rapprochée** (réception non importée) : non vue.
- **Une seule réception montrée** (la plus proche) même quand plusieurs coïncident.
- **Versements déjà comptés deux fois** avant cette version : non corrigés.
- **Exercice clôturé ou période verrouillée** : la sortie (annuler le rapprochement) y est refusée ; un administrateur rouvre l'exercice.

## Fichiers touchés (prévus)

Production : `crates/kesh-db/src/repositories/reconciliation_link.rs` (la lecture par page) ; `crates/kesh-api/src/routes/provider_accept.rs` (chargement de la revue) ; `crates/kesh-api/src/routes/stripe.rs` (service du champ, si nécessaire) ; `kesh-reconciliation` (`ReviewInput`/`Review`) seulement si le champ doit y passer ; catalogues i18n des quatre locales ; `frontend/src/lib/features/provider/` (page de revue, types, libellés, pastille) et leurs tests ; `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/{import-bancaire,reconciliation-bancaire}.tex`. **Plus touchés** : `write_provider_entry`, `rejudge_writing`, `kesh-api/src/errors.rs`. **Modules de production : `kesh-db`, `kesh-api`, `kesh-i18n`, frontend `provider`, et `kesh-reconciliation` si inévitable** (quatre à cinq, sous la borne de la règle de splitting ; si T0 en révèle davantage, découper). Aucune migration attendue.

## Dépendances

- **Epics 81 à 88 (contributeur, TVA)** : `provider_accept.rs` (revue) et, selon T0, `stripe.rs` recoupent leur liste ; **l'Epic 82 modifie `provider_accept.rs` et `stripe.rs`** : signaler avant le développement, le second arrivé résout dans sa branche, jamais dans `main`. Une fiche dont le code change dans un epic absent de `main` se valide après son entrée (§ *Cadence*) : **vérifié le 2026-12-08** sur la branche du contributeur (`epic/82-saisie-recodage`, 828a010ad, contre `main` v0.25.1) : 507 lignes changées dans `provider_accept.rs`, 28 dans `routes/stripe.rs`, et la page de revue (`ProviderReviewPage.svelte`, `provider-review.types.ts`) est réécrite en partie. **La validation de cette fiche attend donc l'entrée de l'Epic 82 dans `main`**, ou se fait sur la branche de release qui le porte ; les lignes citées ici se relisent à ce moment-là.
- Les S1 à S4 **dépendent** de la 96-2 (pastille, patron) ; la 96-2 n'en dépend pas.
- Epic 91 (menus) : aucun fichier commun relevé hors catalogues i18n.

## Questions au Project Lead

- **Q1, répondue le 2026-12-08** : Guy n'utilise ni Stripe, ni PayPal, ni Wise ; le contributeur, oui. La question « un versement a-t-il déjà été compté deux fois ? » est posée à son agent (P1 si oui).
- **Q2, répondue le 2026-12-08** : la page de réconciliation (Story 34-4) garde sa confirmation pour un montant identique déjà comptabilisé ; S4 ne change que la présentation.

## Change Log

- 2026-12-07 — Fiche rédigée (agent de rédaction, Sonnet 5.5) ; décision de Guy : refus à l'acceptation, cinq jours, faux positifs acceptés ; validations P1 (Opus 5.5, 0/1/3/8) et P2 (Sonnet 5.5, 0/0/1/7), remédiées ; promesse fausse `import-bancaire.tex:635` relevée ; passe ciblée P3 préparée, **non lancée**. Le détail de ces passes est dans `git log -p` de cette fiche.
- 2026-12-08 — **Contenu neuf décidé par Guy : « ok pour la version de Beat », signaux gradués au lieu d'un refus fondé sur le montant.** Fiche réécrite entièrement (agent de rédaction, Opus 5.5) : la story ne livre plus que le **bleu** dans la revue des prestataires (aucun refus, `write_provider_entry` intact, aucun code d'erreur neuf, `c` sans ⚠️) ; ce qui existe par niveau est établi au code ; jaune, orange et rouge (identifiant bancaire) vont en § *Suites proposées* (S1 à S4, issues prêtes à ouvrir) ; Q2 nouvelle. Le prompt de la passe ciblée P3 est **supprimé** (caduc : il portait sur la remédiation de l'ancienne fiche). **Ouvre une boucle de validation neuve** (*Review Iteration Rule*, contenu neuf décidé par Guy) : aucune passe n'a encore tourné sur cette rédaction.
- 2026-12-08 — **Q2 tranchée par Guy** : la confirmation de la réconciliation bancaire reste ; S4 réduite à la présentation. Aucun changement pour le périmètre de la 96-2.
- 2026-12-08 — Recoupement avec l'Epic 82 mesuré : la page et la route de la revue des prestataires y changent largement ; validation suspendue jusqu'à son entrée dans `main` (règle de § *Cadence*).
