# Story 119-2 : assistant de démarrage et comptes bancaires (lot de 12 bugs simples)

Status: review

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-2*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Ni migration, ni changement d'API, ni code de TVA.*

**Se développe après la 118-7** (§ *Ce que change la 118-7*).

## Story

En tant qu'utilisateur qui configure Kesh ou gère ses comptes bancaires,
je veux que l'écran garde ce que j'ai saisi, dise pourquoi il refuse et relise ce qui a changé ailleurs,
afin de ne perdre aucune valeur et de ne pas créer deux fois le même compte.

## Comment lire cette fiche

- **Une section par issue, indépendante des autres**, sauf les liens dits : § 2 et § 3 emploient l'aide du § 1 ; § 7 suppose § 3.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), son test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot** : règle à décider, code d'erreur neuf, module inattendu, défaut né du correctif. On l'écrit au Change Log, on ne l'enrichit pas.

Chemins : `A` = `crates/kesh-api/src/routes` ; `P` = `frontend/src/routes/(app)/bank-accounts/+page.svelte` ; `O` = `frontend/src/routes/onboarding/+page.svelte`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #1703 | P3 | `A/bank_accounts.rs` |
| 2 | #1039 | P3 | `A/onboarding.rs`, `A/bank_accounts.rs` (visibilité) |
| 3 | #1002 | P3 | `A/onboarding.rs` |
| 4 | #1345 | P4 | `A/onboarding.rs` |
| 5 | #1831 | P4 | `A/bank_accounts.rs`, quatre catalogues |
| 6 | #1344 | P3 | `O`, quatre catalogues |
| 7 | #1004 | P3 | `O`, quatre catalogues |
| 8 | #1006 | P4 | `O`, quatre catalogues |
| 9 | #2183 | P3 | `P` |
| 10 | #1361 | P3 | `P`, `frontend/src/lib/features/bank-accounts/BankAccountJournalLinkForm.svelte`, quatre catalogues |
| 11 | #1359 | P3 | `P`, quatre catalogues |
| 12 | #1816 | P4 | `P` |

Trois modules de production : `kesh-api`, l'assistant, les comptes bancaires ; et les catalogues de `kesh-i18n`.

**Tests Rust neufs** : dans un fichier neuf, `crates/kesh-api/tests/assistant_et_comptes_bancaires_e2e.rs`. `onboarding_audit_e2e.rs` est changé par la TVA, l'Epic 41 et l'Epic 80 : ne pas y toucher.

## § 1 — #1703 : un compte devenu groupe se lie à la création

**Défaut.** À la création d'un compte bancaire, « imputable » n'est jugé que sur le pool, avant la transaction (`A/bank_accounts.rs:1087`). La relecture sous verrou (`locked_ledger_type`, `:495`) lit le type, l'état actif et la devise, non `postable`. Un compte du plan devenu groupe entre les deux est lié quand même. La modification et le geste *Lier* le rejugent au dépôt.

**Voulu.** La création le refuse, avec le même code, `ACCOUNT_NOT_POSTABLE`.

**Correctif.** Une aide `pub(crate) refuse_if_not_postable_in_tx(tx, company_id, account_id)` :

- elle lit par `accounts::fee_account_facts_in_share_mode` (`kesh-db/src/repositories/accounts.rs:895`), qui rend déjà `postable` sous verrou partagé ;
- compte actif et non imputable : `DbError::accounts_not_postable`, le numéro lu par `accounts::number_in_company`, sur le seul chemin du refus.

L'appeler dans `create_once` (`:1494`) si un compte est lié, **juste après** `recheck_ledger_type_in_tx`. **`accounts.rs` ne change pas** (Epic 80).

⛔ Ne pas employer `ensure_postable_if_active_in_tx` ici : sa lecture ordinaire ouvrirait l'instantané avant l'écriture d'ouverture, ce que le commentaire de `create_once` interdit.

**Test rouge.** Course, sur le modèle de `creation_croisee_avec_un_retypage` (`credit_card_e2e.rs:846`) : une transaction tient la ligne du compte et pose `postable = FALSE` ; la création attend à la relecture du type ; après le commit, `400 ACCOUNT_NOT_POSTABLE`, aucun compte. Même cas avec un solde d'ouverture : aucune écriture.

## § 2 — #1039 : l'assistant ne relit pas le type du compte lié

**Défaut.** L'étape bancaire (`set_bank_account`, `A/onboarding.rs:635`) ne juge le compte lié que sur le pool (`:681-695`). Un compte changé en charge entre-temps est lié. Le commentaire de `validate_journal_account_id` (« l'étape bancaire de l'assistant, non ») l'écrit comme une limite.

**Correctif.** Rendre `recheck_ledger_type_in_tx` `pub(crate)` et l'appeler dans la transaction de l'étape, si un compte est lié, avec `BankAccountKind::Bank` et `provider: false` :

- **après** `lock_company` et **avant** `refuse_future_claim_account`, donc avant tout verrou sur `bank_accounts` : c'est l'ordre des autres routes ;
- le pré-vol sur le pool **reste** : `bank_step_form_refusal_precedes_the_step_refusal` (`onboarding_bank_account_e2e.rs`) exige qu'un mauvais type soit refusé avant l'étape. Ce test ne change pas.

Corriger les deux commentaires qui décrivent la limite (`A/bank_accounts.rs`, au-dessus de `:1038` et dans la fonction).

**Test rouge.** Même course qu'au § 1, retypage en charge, sur `POST /onboarding/bank-account` : `400 INVALID_ACCOUNT_TYPE`, étape toujours à 6, aucun compte.

## § 3 — #1002 : un lien inchangé est refusé, un lien neuf est jugé hors transaction

**Défaut.** Même appel : `require_postable = true` s'applique même au lien déjà enregistré. Le renvoyer après que le compte est devenu non imputable rend `400 ACCOUNT_NOT_POSTABLE`. Le `PUT` d'un compte bancaire l'accepte (`kesh-db/src/repositories/bank_accounts.rs`, « seulement s'il change »).

**Voulu.** Comme le `PUT`, exactement : « imputable » n'est jugé que si le lien change, et dans la transaction. **Un lien vers un compte archivé reste refusé (404), changé ou non** : le `PUT` le refuse aussi. L'issue dit « archivé ou non imputable » ; seule la seconde moitié est vraie de la règle qu'elle prend pour modèle.

**Correctif.** Au pré-vol, `require_postable: false`. Dans la transaction, après la relecture du § 2 :

1. lire le lien du compte principal par une lecture `FOR UPDATE` au même filtre que `upsert_primary_in_tx` (`company_id`, `is_primary = TRUE`, `archived = FALSE`) ;
2. s'il n'y a pas de compte principal ou si le lien change, appeler `refuse_if_not_postable_in_tx` (§ 1).

**Test rouge.** Étape franchie avec le lien 1020, remise à 6 par le montage, 1020 rendu non imputable en base : renvoyer le même lien avec un autre nom de banque → 200, lien gardé (400 aujourd'hui). Contre-preuve : un lien **changé** vers un groupe → `400 ACCOUNT_NOT_POSTABLE`. `bank_step_validates_like_the_creation` reste vert, non modifié.

**Manuel.** `onboarding.tex`, étape du compte bancaire : « Un compte lié devenu groupe reste accepté si vous ne le changez pas ; un nouveau choix doit être un compte imputable. »

**Si § 1 sort**, son aide se fait ici ; **si § 2 sort**, sa relecture aussi.

## § 4 — #1345 : le refus de longueur parle d'une société à une personne

**Défaut.** `A/onboarding.rs:549-560` : « prénom nom » est jugé par `validate_company_name_for_qr`. Prénom et nom de 35 lettres chacun : « Le nom de la société dépasse 70 caractères (71) ».

**Correctif.** Dans `set_coordinates`, quand le nom est composé, juger d'abord sa longueur (`kesh_qrbill::validation::NAME_MAX`) : « Le prénom et le nom dépassent ensemble 70 caractères ({n}, espace compris) : raccourcissez l'un ou l'autre. » Même code `VALIDATION_ERROR`, même statut 400. En français seulement, comme ses voisins (#710). `validate_company_name_for_qr` et la route de l'Organisation ne changent pas.

**Test rouge.** 35 + 35 : 400 et ce message, avec 71. 35 + 34 : accepté. Une raison sociale de 71 signes garde son message.

**Manuel.** `onboarding.tex:139` : « Ensemble, espace compris, ils ne dépassent pas 70 caractères. »

## § 5 — #1831 : le refus d'un caractère caché ne dit pas lequel

**Défaut.** Nom du compte d'un prestataire (PayPal, Wise, Stripe), `A/bank_accounts.rs:748` : « ne peut contenir ni saut de ligne ni caractère de contrôle », sans le caractère ni sa place. La description, elle, les nomme (`:577-587`).

**Correctif.** Sortir de `normalize_description` le calcul de la position (texte reçu, blancs de tête comptés) et du point de code, et l'employer aux deux endroits. La clé `error-provider-account-hidden-char` reçoit `$position` et `$code` par `t_args`, **passés en texte** ; quatre locales : « Le nom du compte du prestataire contient un caractère interdit à la position { $position } ({ $code }) : saut de ligne, caractère de contrôle ou caractère invisible. » Le message de la description ne change pas d'un signe.

**Test rouge.** Dans le module de tests de `bank_accounts.rs` : « PayPal{U+200B}www » → le message contient « position 7 » et « U+200B » ; deux espaces en tête → « position 9 ». Les tests de la description restent verts, non modifiés.

**Manuel.** `comptes-prestataires.tex:98` (libellé PayPal, les autres y renvoient) : « 120 caractères au plus, sans saut de ligne ni caractère invisible ; le refus nomme le caractère et sa place. » Vaut aussi pour § 12.

## § 6 — #1344 : la raison sociale saisie avec un prénom et un nom se perd

**Défaut.** `O:196-222` et `A/onboarding.rs:549` : prénom et nom priment ; la raison sociale saisie disparaît sans un mot.

**Voulu (dessin de Guy, 2026-12-27).**

1. Raison sociale remplie : prénom et nom sont grisés. Prénom **ou** nom rempli : la raison sociale est grisée. Un champ fait de blancs compte pour vide.
2. Vider le champ rouvre l'autre côté.
3. Une courte phrase, liée au champ, dit pourquoi il est grisé.
4. **Les trois remplis** (remplissage automatique du navigateur) : personne n'est bloqué. Prénom et nom priment et restent modifiables ; seule la raison sociale est grisée, sa valeur visible.
5. Le serveur ne change pas.

**Correctif.** Deux valeurs dérivées dans `O`, dont `submitCoordinates` reprend la première :

- `isPerson` : prénom ou nom non vide après `trim()` → `disabled` sur `coord-name` ;
- `isCompany` : `!isPerson` et raison sociale non vide → `disabled` sur `coord-firstname` et `coord-lastname`.

Ce seul ordre donne le point 4. Phrases visibles sous le côté grisé, citées par `aria-describedby` : « Vous avez saisi un prénom ou un nom : effacez-les pour saisir une raison sociale. » et « Vous avez saisi une raison sociale : effacez-la pour saisir un prénom et un nom. » Le corps envoyé ne change pas.

**Test rouge.** Fichier neuf `frontend/src/routes/onboarding/onboarding-coordinates-exclusive.test.ts` : chaque sens ; prénom seul ; blancs ; vider rouvre ; les trois remplis d'un coup (raison sociale grisée et visible, prénom et nom actifs, envoi possible). Les specs E2E de l'assistant ne remplissent que la raison sociale : elles restent vertes.

**Manuel.** `onboarding.tex:138` : une phrase (l'un grise l'autre ; effacer rouvre ; si les trois sont remplis, prénom et nom comptent).

## § 7 — #1004 : l'étape du compte bancaire écrase le compte existant

**Défaut.** `O:236-300` : quand un compte principal existe déjà, l'étape s'ouvre vide et présélectionne 1020. L'envoi efface la description et remplace le lien. **Il efface aussi le QR-IBAN**, champ facultatif envoyé à `null` (`upsert_primary_in_tx` écrit toujours `qr_iban`) : l'issue ne le dit pas.

**Voulu.** L'étape montre le compte existant. La présélection de 1020 ne vaut que pour un compte neuf.

**Correctif.** À l'entrée de l'étape 6, lire aussi `fetchCompanyCurrent()` (déjà importé ; `bankAccounts` y donne tous les champs, le type `BankAccountJson` du frontend reçoit `journalAccountId`, que le serveur rend déjà). S'il y a un compte `isPrimary` :

- préremplir banque, IBAN, QR-IBAN, description et compte lié ; pas de présélection, même si son lien est vide ;
- un lien absent des options proposées, mais présent dans le plan lu, y est ajouté par `withCurrentAccount`, comme à la page des comptes ;
- un lien introuvable dans le plan lu (compte archivé, ou liste en échec) : tant que l'utilisateur ne touche pas au sélecteur, **ne pas envoyer** `journalAccountId`. Absent veut dire inchangé pour le serveur. Le champ devient facultatif dans `BankAccountStepPayload`, son commentaire suit.

Pendant cette lecture, les champs de texte sont inactifs et l'envoi est retenu. **Si elle échoue**, l'envoi reste retenu, avec le motif et un bouton *Réessayer* (clés neuves, quatre locales) : envoyer à l'aveugle écraserait. « Configurer plus tard » reste actif. L'échec de la seule liste du plan garde son comportement.

**Test rouge.** Fichier neuf `frontend/src/routes/onboarding/onboarding-bank-prefill.test.ts` : compte existant, envoi sans rien toucher → les cinq valeurs repartent à l'identique ; lien vide → `null`, pas 1020 ; aucun compte → 1020 ; compte archivé lié → champ absent du corps ; lecture en échec → rien ne part, *Réessayer* relit. `onboarding-bank-step.test.ts` ne simule pas `fetchCompanyCurrent` : lui donner une réponse sans compte, sans changer ses attentes.

**Manuel.** `onboarding.tex:151` (« Kesh propose le compte 1020 s'il existe ») : « Si un compte principal existe déjà, l'étape reprend ses valeurs. Si Kesh ne peut pas les lire, il le dit et n'enregistre rien : cliquez sur *Réessayer*, ou sur *Configurer plus tard*. » `comptes-bancaires.tex`, § *La description d'un compte* : vérifier que la phrase sur 1020 reste vraie.

## § 8 — #1006 : Entrée ne fait rien pendant le chargement, sans explication

**Défaut.** `O:480` : l'envoi est ignoré tant que la liste se charge. Seul *Enregistrer* se grise.

**Correctif.** Au-dessus des deux boutons, tant que l'envoi est retenu par un chargement, un texte `role="status"` : « Chargement des comptes… Vous pourrez enregistrer dans un instant. » **Décision écrite : « Configurer plus tard » reste actif**, comme aujourd'hui ; il n'emploie pas la liste.

**Test rouge.** Dans `onboarding-bank-step.test.ts`, à côté de « l'étape ne s'envoie pas avant la fin du chargement » : le texte est là pendant, absent après ; « Configurer plus tard » est actif.

## § 9 — #2183 : le solde d'ouverture d'un compte clos ailleurs rejoue le même refus

**Défaut.** `P:664` : le `catch` de `confirmOpeningBalance` affiche le message, sans relire. Compte clos (`BANK_ACCOUNT_CLOSED`) ou archivé (`BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`) ailleurs : le dialogue reste ouvert et chaque essai échoue.

**Correctif.** Après le message, `await refreshAfterVersionConflict(err, true)` (`P:1291`) : elle connaît déjà ces deux codes, relit, ferme et pose l'avis « n'est plus affiché ». Compléter son commentaire, et celui de `confirmOpeningBalance`.

**Test rouge.** `bank-accounts-conflict-page.test.ts`, un cas par code, sur le modèle de l'archivage : une relecture, dialogue fermé, avis. Contre-preuve : `OPENING_COMPLEMENT_ACCOUNT_MOVED` garde le dialogue et le message, sans relecture.

**Manuel.** `comptes-bancaires.tex:214` : retirer le solde d'ouverture de la liste des refus « sans relecture », et l'ajouter à ceux qui ferment l'action.

## § 10 — #1361 : *Lier* et *Délier* rejouent la version périmée

**Défaut.** `BankAccountJournalLinkForm.svelte`, les deux `catch` : après un 409, le formulaire garde la version lue à l'ouverture ; chaque clic rend le même 409.

**Voulu.** Kesh relit le compte, montre le lien enregistré et repart de sa version. Il ne renvoie rien seul.

**Correctif.** Une prop `onConflict`, que la page branche sur `refreshAfterVersionConflict(err, true)` (elle couvre aussi le compte clos ou archivé). Dans les deux `catch`, une seule fonction :

- `refreshAfterVersionConflict` rend désormais un booléen, celui de `reload()` (`false` si elle n'a rien relu) ; ses appelants actuels l'ignorent. `onConflict` le transmet ;
- sur `OPTIMISTIC_LOCK_CONFLICT` **et relecture réussie**, le message devient « Conflit de version : le compte a été relu. La liste montre le lien enregistré ; refaites votre choix si nécessaire. » ; sinon, celui du serveur : ne jamais dire « relu » quand la relecture a échoué ;
- donc `const relu = await onConflict?.(err)` d'abord, le message ensuite. **Ne plus lire de prop après** : la page a pu fermer le formulaire.

Rien d'autre : la page rend un nouvel objet `bankAccount`, l'effet existant remet la sélection sur le lien relu, et l'envoi suivant lit la nouvelle version. Le test ci-dessous le prouve ; s'il dément l'effet, remettre la sélection depuis la page.

La clé existante `bank-accounts-conflict-reloaded` (« enregistrez de nouveau ») ne convient pas : après la remise au lien relu, le bouton est inactif.

**Test rouge.** Dans `bank-accounts-conflict-page.test.ts` : 409 à *Lier*, compte relu en version 2 avec un autre lien → le sélecteur le montre, le message aussi, le clic suivant part avec la version 2. Deuxième cas : seul le nom a changé, lien identique → le choix non enregistré revient au lien enregistré. Troisième : *Délier*. Quatrième : compte relu clos → formulaire fermé, avis. Cinquième : la relecture échoue → le message du serveur, pas « relu ».

**Manuel.** `comptes-bancaires.tex:214`, dernière phrase (« ne relisent pas encore… rechargez la page ») : la remplacer par la règle.

## § 11 — #1359 : une réponse perdue, un second clic, deux comptes

**Constat (question de l'issue).** Aucune unicité de l'IBAN, en base ni au serveur : **un second envoi sans solde d'ouverture crée un second compte bancaire**.

**Avec un solde d'ouverture non nul, non** (un solde « 0 » ne passe aucune écriture, `A/bank_accounts.rs:1163` : il vaut « sans solde », et l'avis le couvre). **Ce n'est pas un P1.** Lu au code :

- `create_once` prend d'abord la ligne de la société (`acquire_company_sentinel_lock`) : deux envois se suivent, ils ne se croisent pas ;
- l'écriture d'ouverture passe **avant** l'`INSERT` du compte, dans la même transaction ;
- `create_opening_complement_in_tx` (`kesh-db/src/repositories/opening_complement.rs:640-677`) verrouille le compte du plan et refuse s'il porte déjà une ligne : `409 OPENING_COMPLEMENT_ACCOUNT_MOVED`. La première écriture l'a mouvementé ;
- le refus annule tout : ni seconde écriture, ni second compte. `bank_account_opening_balance_e2e.rs:792` et `:985` tiennent déjà ce refus.

Reste l'utilisateur qui choisit un **autre** compte lié au second envoi : c'est une autre saisie, qu'il voit.

**Correctif.** Dans le `catch` de `submitCreate` (`P:1070`), sur une issue inconnue :

- employer **`isSettlementOutcomeUnknown`**, non `isUnknownOutcome` que propose le fichier d'epic : `unknown-outcome.ts` réserve la règle large aux écritures qu'un second envoi doublerait, et une panne pendant le `COMMIT` revient en 5xx ;
- `const relue = await reload({ silent: true })` : le formulaire et la saisie restent ;
- avis `role="alert"` au-dessus des boutons : « La réponse du serveur n'est pas parvenue : le compte a peut-être été créé. Vérifiez la liste ci-dessous avant de recommencer. » ; si la relecture échoue : « … Rechargez la page pour vérifier avant de recommencer. » ;
- l'avis remplace le message d'erreur et s'efface au prochain envoi et à la fermeture du formulaire. Ni fusion, ni blocage : un doublon d'IBAN peut être voulu.

**Test rouge.** Fichier neuf `bank-accounts-create-unknown-page.test.ts` : `NETWORK_ERROR` puis 500 → relecture, avis, saisie gardée, un seul `POST` ; relecture en échec → l'autre texte ; 400 → message du serveur, aucune relecture. **Test Rust de garde, vert d'emblée** : deux `POST` identiques avec solde → 201 puis 409, un compte, une écriture.

**Manuel.** `comptes-bancaires.tex`, après la création : l'avis et ce qu'il demande ; Kesh n'interdit pas deux comptes au même IBAN.

## § 12 — #1816 : un libellé de prestataire trop long est coupé en silence

**Défaut.** `P:1499` : `maxlength` coupe à 120 signes ce qu'on colle ; le refus de `validateProviderFields` (`P:738`) ne se voit jamais.

**Correctif.** Retirer l'attribut. Le message existe, dans les quatre langues, pour les trois prestataires. La description (`P:1683`, `P:1985`) relève de #1005 : ne pas y toucher.

**Test rouge.** `bank-accounts-page-paypal.test.ts` : pas d'attribut `maxlength` ; 121 signes → le message, aucun envoi.

**Manuel.** Avec § 5.

## Ce que change la 118-7

Lu sur `origin/story/118-7-facture-email-reponse-perdue` (`a3d09fdaf`), branche qui contient aussi la 118-5 :

- `A/bank_accounts.rs` : les transactions s'ouvrent par `begin_sur(pool)` et se valident par `commit(tx)` (`A/tx.rs`), dans `create_once` et sept autres fonctions. **Aucune règle ne change**, ni aucun code d'erreur : un `COMMIT` en échec reste une erreur 500. Nos gestes sont à quelques lignes ; garder les deux côtés.
- Les numéros de ligne de ce fichier bougent d'une vingtaine au plus : les relire à l'étape 0.
- `unknown-outcome.ts` : commentaires seulement. Les deux fonctions sont inchangées ; § 11 ne modifie pas ce fichier.
- **`A/onboarding.rs` n'y est pas** : `set_bank_account` garde son `state.pool.begin()`. Ne pas le convertir ici.
- Quatre catalogues, `i18n-keys.test.ts` et `notice-inventory.test.ts` : recompter après la fusion.

## Autres recoupements

| Branche | Fichier commun | Suite |
|---|---|---|
| TVA (`8e056edc9`) | `onboarding.tex` (`:168`), `comptes-prestataires.tex` (`:257-259`) | autres blocs |
| TVA, Epics 41 et 80 | `onboarding_audit_e2e.rs` | non touché ici |
| Epic 80, 116 | `kesh-db/src/repositories/accounts.rs` | non touché ici |

## Tâches

- [x] 0. Reprendre la branche d'epic après l'entrée de la 118-7 ; rejouer les prémisses et les lignes citées.
- [x] 1 à 12. Une par section : test rouge, correctif, manuel, commit.
- [x] 13. Greper chaque symptôme corrigé (commentaires, manuels, tests, replis des quatre locales) ; contrôler la règle « manuel » de chaque section.
- [x] 14. Compteurs i18n recomptés depuis la source.
- [x] 15. Contrôle de recoupement : `git diff --name-only` contre la TVA, les Epics 41, 80, 115 et 118.
- [x] 16. Recette visuelle, base de démonstration, captures hors du dépôt : coordonnées (chaque côté grisé ; les trois remplis), étape bancaire (chargement, préremplie, lecture en échec), avis d'issue inconnue, conflit à *Lier*, avis « n'est plus affiché » après le solde d'ouverture, libellé de 121 signes.
- [ ] 17. E2E complet et gate Rust complet à la clôture ; `textes_coherents` lancé, non modifié.

## Notes de version (à reprendre au CHANGELOG)

- Assistant : la raison sociale et le couple prénom et nom s'excluent à l'écran ; plus rien ne se perd en silence.
- Assistant : l'étape du compte bancaire reprend le compte principal déjà enregistré au lieu de l'écraser, QR-IBAN compris.
- Assistant : le refus d'un prénom et d'un nom trop longs dit quoi raccourcir.
- Comptes bancaires : après une réponse perdue à la création, Kesh relit la liste et prévient du doublon possible.
- Comptes bancaires : *Lier*, *Délier* et le solde d'ouverture relisent le compte quand il a changé ailleurs.
- Comptes de prestataire : un libellé trop long est refusé, non coupé ; un caractère invisible est nommé.

## Angles morts assumés

- § 2 et § 3 : l'étape bancaire n'est pas rejouée sur interblocage, comme avant ; l'utilisateur renvoie.
- § 6 : un appel direct à l'API avec les trois champs garde la règle d'avant (prénom et nom priment).
- § 7 : un compte principal **clos** n'est pas rendu par `/companies/current` (`companies.rs:752`) mais serait écrasé par l'étape ; quasi inatteignable pendant l'assistant.
- § 7 : un lien vers un compte archivé se lit « Non configuré » à l'étape ; il est gardé si l'on n'y touche pas, l'écran et le manuel le disent, et il se voit à la page *Comptes bancaires*.
- § 11 : rien n'empêche un second compte au même IBAN si l'utilisateur renvoie malgré l'avis.
- § 3 : un lien inchangé vers un compte devenu compte débiteurs ou créanciers (rôle posé après coup) reste refusé à l'étape bancaire (`400`), là où la modification d'un compte ne juge que le changement. L'utilisateur en sort en choisissant un autre compte lié ou *Non configuré*, ou par *Configurer plus tard*. Rien n'est écrit.

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #1359 emploie la règle large d'issue inconnue ; #1004 préremplit aussi l'IBAN et le QR-IBAN, que l'envoi effaçait ; #1002 suit le `PUT` à la lettre (un compte archivé reste refusé). #1359 n'est pas un P1 (§ 11). #1816 et #1831 ajoutées le même jour, sur réponse de l'agent du contributeur.
- 2026-12-27 : validation P1 (Sonnet), 0/0/0/5 ; L1 à L5 corrigés : § 10 (« relu » seulement si la relecture a réussi), § 3 (phrase au manuel), § 7 (catalogues, angle mort du compte clos), § 11 (solde nul). #1359 confirmé.
- 2026-12-27 : validation P2 ciblée (Opus), 0/0/0/1 ; L1 corrigé (§ 7, manuel : lecture en échec). **Validation terminée.** Tendance : 0/0/0/5, 0/0/0/1 ; modèles : Sonnet, Opus.
- 2026-12-27 : développée (Opus 5.6) sur `9aba5fdbb` (premier lot réuni : 119-1, 119-3, 119-6), **sans attendre la 118-7** : décision de l'orchestrateur, qui remplace l'ordre écrit en tête et la tâche 0. `pool.begin()` est laissé tel quel. Écarts à la fiche :
  - § 10 : `refreshAfterVersionConflict` reçoit une option `silent`, employée par *Lier* et *Délier*. Sans elle, une relecture en échec remplaçait tout l'écran par l'erreur de chargement, et le message du serveur, que le cinquième test demande, ne se voyait pas.
  - § 7 : les champs de texte restent inactifs aussi après l'échec de la lecture, pour que *Réessayer* n'écrase pas une saisie.
  - § 11 : l'avis s'efface à l'envoi réel, non sur une saisie refusée avant de partir. Le test « B2 » de `bank-accounts-page.test.ts` attendait le message générique sur une exception : il attend l'avis.
  - § 4 : `coordinates_rejects_a_composed_name_over_70_1226` attend le nouveau message.
  - § 5 : la règle du libellé, écrite à PayPal, est rappelée par un renvoi à Wise et à Stripe.
- 2026-12-27 : revue de code P1 (Sonnet), 0/0/0/9, un lot. Manuel : borne commune de 70 (L8), 1020 pour un compte neuf (L1), lien gardé (L2, dit aussi à l'écran). Sélecteur du compte lié inactif tant que le compte enregistré n'est pas lu (L3). Texte de chargement retiré quand la lecture a échoué (L5). *Annuler* inactif pendant l'envoi de la création, comme les autres dialogues (L6). Substitution éprouvée par HTTP et dans les quatre catalogues (L7). L4 : angle mort. L9 : déjà corrigé à `5f5dd5465`.
- 2026-12-27 : réunion avec le lot 2 (119-3, 119-4, 119-5). Conflits : le registre et trois gardes i18n, les deux côtés gardés. Compteurs confirmés par leurs gardes : `sitesTotal` 5861, candidates 264 (`conforme` 238), clés du domaine 610. Verts sur l'arbre réuni : Vitest entier (626 fichiers, 11286 tests), `check`, `lint-i18n-ownership`, `build`, `fmt`, `clippy --workspace --all-targets`, 1585 tests Rust ciblés. Gate Rust complet et E2E complet à lancer.
- 2026-12-27 : revue de fusion P1 (Opus), 0/0/1/4, corrigée en un commit. Ici, L1 : liste des comptes en échec et lien enregistré, l'écran ne dit plus que le lien gardé, avec le motif (test rouge d'abord). M1, L4 à la fiche 119-1 et au fichier d'epic ; L2 au guide de l'API ; L3 au manuel.

## Dev Agent Record

Modèle : Opus 5.6. Un commit par issue, un pour une phrase de manuel (#1004), un pour les compteurs, un pour deux tests. Douze issues faites, aucune sortie du lot. Ni migration, ni code de TVA, ni changement de forme de l'API.

**Rouge**, sur le code de production de `9aba5fdbb`, tests neufs posés : frontend, 25 échecs sur 414 dans 6 des 24 fichiers ciblés ; Rust, 5 échecs sur 6. Le sixième est la garde du § 11, verte d'emblée comme la fiche le dit. Rouges Rust lus : `201` au lieu de `400` (§ 1), `200` au lieu de `400` (§ 2), « Le nom de la société… » (§ 4), message sans position (§ 5).

**Vert** : Vitest entier (619 fichiers, 11120 tests), `check` (0 erreur), `lint-i18n-ownership`, `build` ; `fmt`, `clippy --workspace --all-targets` ; `cargo nextest` ciblé, 1572 tests (unitaires de `kesh-api`, `kesh-i18n`, comptes bancaires, assistant, `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, `le_manuel` et lexiques de `kesh-db`) : 1571 verts, un rouge, le test du § 4 ci-dessus, corrigé, puis rejoué avec les tests neufs (deux binaires, 37 tests verts). Le frontend a été rejoué en entier, E2E ciblé compris, après `npm ci` (svelte 5.57.3, vitest 4.1.12) : un premier passage employait des dépendances périmées, comme le rouge ci-dessus et 21 des 22 mutations du frontend. Manuel d'utilisation construit hors du dépôt, les dix phrases relues dans le PDF aplati.

**E2E ciblé**, base jetable : 32 verts, 1 ignoré, 5 rouges, tous de la KF-029 (`onboarding-path-b` `:65` et `:92`, `onboarding` `:57`, `:77` et `:150`), nommés à `docs/testing.md`.

**Mutations** : 27 jouées (22 au frontend, 5 en Rust), toutes tuées ; « envoi après une lecture en échec » a d'abord survécu, son test est renforcé et la tue. Source restaurée, `git diff` vide.

**Compteurs** relevés par leurs gardes : `sitesTotal` 5852 → 5861 ; déclarations candidates 261 → 262 (`conforme` 235 → 236) ; clés du domaine 604 → 609 ; jeton `bankName` de l'assistant 5 → 7.

**Captures** avant et après, hors du dépôt, données inventées (`kesh-gate-logs/e119/119-2/captures/`). La relecture en échec, le chargement et la réponse perdue y sont simulés ; le retour à l'étape 6 avec un compte enregistré aussi. Les messages du serveur (§ 4, § 5) sont ceux de la branche dans les deux jeux : seul le frontend « avant » vient de la base.

**Recoupement** (`git merge-tree`) : `i18n-keys.test.ts` (compteur) avec l'intégration de la TVA, les loyers, la 119-4 et la 119-5. Avec la 118-8, qui contient la 118-7 : `bank_accounts.rs` et les catalogues se fusionnent sans conflit ; restent `i18n-keys.test.ts`, `notice-inventory.test.ts` et `sprint-status.yaml`, dont les deux derniers viennent du premier lot.

**N'a pas tourné** : l'E2E complet et le gate Rust complet (tâche 17).
