# Story 120-5b : la session (lot de 2 bugs)

Status: in-progress

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API.*

*Issue de la 120-5, coupée en deux après sa première passe de validation : 120-5a (menu) et 120-5b (session).*

## Story

En tant qu'utilisateur connecté,
je veux que l'écran me dise quand Kesh ne répond pas, et pourquoi ma session s'est fermée,
afin de ne pas attendre sans fin ni croire à une autre cause.

## Comment lire cette fiche

- **§ 1 (#2288) ne change qu'une chose : l'attente a une fin.** Tout le reste du renouvellement garde son comportement, y compris là où il est imparfait. Un développeur ou une revue qui veut « en profiter pour » s'arrête et le signale.
- **§ 2 (#903) est indépendant** du § 1 : il peut partir seul. Fait après lui, il touche les mêmes fonctions.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `A` = `frontend/src/lib/shared/utils/api-client.ts` ; `S` = `frontend/src/lib/app/stores`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2288 | P2 | `A`, `api-error.ts` (même dossier), `S/auth.svelte.ts`, `frontend/src/lib/features/reconciliation/group-settlement.ts` |
| 2 | #903 | P4 | `A`, `S/auth.svelte.ts`, `S/session-idle.svelte.ts` |

**Modules touchés : deux** (session et client d'API ; rapprochement, une condition).

## § 1 — #2288 : l'écran attend sans fin un serveur muet

**Défaut.** Quand une requête reçoit un 401, elle attend `refreshTokens` (`A:233`), qui attend `doRefresh` (`A:115`) : deux `fetch` sans échéance, `/auth/refresh` puis `/auth/me`. Un serveur qui accepte la connexion sans répondre laisse l'écran en attente, et avec lui toutes les requêtes suivantes, qui partagent ce renouvellement. Au démarrage, `hydrate()` (`S/auth.svelte.ts`) attend de même, d'abord son propre `/auth/me`, puis `tryRefresh` : la page reste blanche.

### Pourquoi ne pas abandonner le renouvellement, comme l'issue le suggère

L'issue demande qu'à l'échéance le renouvellement compte comme échoué et qu'une requête suivante réessaie. **C'est dangereux.** Le serveur change le jeton à chaque renouvellement. S'il a traité la demande sans que la réponse arrive, le navigateur garde l'ancien jeton. Présenté de nouveau plus de 30 secondes après (`ROTATION_GRACE_SECS`, `crates/kesh-api/src/routes/auth.rs:676`), ce jeton passe pour volé, et le serveur **ferme toutes les sessions du compte** (`docs/api-external.md:4243`).

On borne donc **l'attente**, jamais le renouvellement.

### Correctif

1. **Requêtes** (`refreshTokens`). La fin de session s'accroche au renouvellement, et c'est cette promesse que l'on attend, 30 secondes au plus (`REQUEST_TIMEOUT_MS`), par une course avec un minuteur levé dans un `finally` :

   ```ts
   const fin = sharedRefresh().then((ok) => {
   	if (!ok && !authState.restoreHold) expireSession();
   	return ok;
   });
   ```

   - Une seule règle, à temps comme en retard : rien d'autre à écrire pour l'échec tardif.
   - Réponse à temps : **rien ne change**, succès comme échec, sous `restoreHold` ou non.
   - Délai dépassé : `apiHealth.setDegraded()`, et la requête jette une `ApiError` de code neuf `SESSION_RENEWAL_TIMEOUT`, `status: 0`, au message existant `error-timeout` (« Le serveur ne répond pas. Réessayez ultérieurement. »). Ni effacement de la session, ni redirection.
2. **Le renouvellement continue**, sous le même partage (`refreshPromise`). Aucun `signal`, aucun second envoi tant qu'il vit : la requête suivante attend le même, 30 secondes au plus elle aussi.
3. **Sa réponse tardive a le même effet qu'aujourd'hui** :
   - réussi, les cookies sont posés et la requête suivante aboutit ;
   - échoué, la session se termine comme aujourd'hui (`expireSession`, sauf `restoreHold`), même si plus personne n'attend : c'est ce que fait `fin`. Sans cela, l'ancien jeton serait représenté au clic suivant, à un moment quelconque : c'est le cas dangereux ci-dessus, que l'on aurait élargi.
4. **Démarrage** (`S/auth.svelte.ts`).
   - `tryRefresh` a la même attente bornée ; dépassée, elle pose le bandeau et rend `false`. L'échec tardif n'y a pas de suite : ce chemin ne redirige jamais.
   - Le premier `/auth/me` de `hydrate()` reçoit un `AbortController` et un minuteur de 30 secondes, **levé après la lecture du corps**. L'abandonner est sans danger : c'est une lecture. Le `catch` existant pose déjà le bandeau et garde l'identité (#347).
   - La restauration de l'identité (`hydrate()`) prend au plus une minute, puis l'écran de connexion paraît, avec le bandeau. Les lectures qui la suivent (`(app)/+layout.ts`) ont déjà leur échéance et leurs rejeux ; elles ne changent pas.

### Pourquoi un code distinct, et non `TIMEOUT`

`TIMEOUT` veut dire « la réponse ne m'est pas parvenue : l'opération a pu aboutir ». `isUnknownOutcome` (`unknown-outcome.ts:35`) le lit ainsi, et les gestes d'argent et d'envoi ferment alors leur fenêtre ou figent leur formulaire. Ici, le 401 prouve que **rien n'a été exécuté** : l'issue est connue, et la saisie doit rester. Le `TIMEOUT` de la requête elle-même, rejeu compris, ne change pas.

Lecteurs du code et du statut relevés dans `frontend/src` (hors tests) ; **un seul est à modifier**, `netRefusal` :

| Lecteur | Ce qu'il fait du code neuf |
|---|---|
| `isUnknownOutcome`, `isSettlementOutcomeUnknown` (`status: 0`, ni 502, ni 504, ni 5xx) | faux : règlement, avoir, e-mail, rappels, virements, factures, décomptes, sauvegarde et restauration prennent leur branche d'erreur ordinaire |
| `vat-recoding-envoi.ts:66` (`estPerdue`, qui lit les codes) | faux : erreur globale avec son message ; les lots acceptés restent au compte rendu |
| `AdminRestorePanel`, `importErrorMessage` | branche par défaut : le message de l'erreur ; l'import reste proposé |
| `netRefusal` (`frontend/src/lib/features/reconciliation/group-settlement.ts:500`) | **à modifier** : tout statut hors de 400 à 499 y est « non confirmé ». Le code neuf doit y être un refus sûr, comme l'est déjà un 401 : une condition de plus, en tête, et une phrase au doc-comment |
| `entry-pieces.ts:40` | plus « inconnu » : cause ordinaire `other` |
| `rate-lookup.ts:88` (`isTransientFailure`, `frontend/src/lib/features/journal-entries/`) | tenu pour définitif, comme `TIMEOUT` aujourd'hui : le cours reste « à saisir » pour ce formulaire. Rien à coder |
| Écrans de connexion et de mot de passe oublié | jamais atteints : leurs routes ne passent pas par le renouvellement |
| Bandeau « Kesh ne répond pas » (`apiHealth`) | ne lit pas le code : `refreshTokens` l'allume elle-même |
| Rejeu des lectures (`fetchWithRetry`) | l'erreur naît après lui : aucun nouvel essai |

Le code est une constante exportée d'`api-error.ts` (module sans dépendance), lue par `api-client.ts` et `group-settlement.ts`. Il ne vient pas du serveur : ni guide de l'API, ni catalogue. À l'étape 0, refaire ce relevé (`TIMEOUT`, `NETWORK_ERROR`, comparaisons de `status`).

**Ce qui ne change pas, volontairement** : une coupure réseau ou un `5xx` au renouvellement déconnecte toujours ; `/auth/me` relu après un renouvellement n'a pas d'échéance propre, l'attente du point 1 le couvrant. Changer la première règle demanderait de décider quand représenter le jeton, contre le guide de l'API ; ce serait une autre story.

**Tests rouges** (`api-client.test.ts`, horloge simulée ; `auth.svelte.test.ts` pour `hydrate`) :

1. `/auth/refresh` muet : à 30 s, la requête jette `SESSION_RENEWAL_TIMEOUT`, au message de `error-timeout` ; `isUnknownOutcome` et `isSettlementOutcomeUnknown` rendent faux ; bandeau posé ; ni `clearSession`, ni redirection ; aucun `signal` n'est passé au `fetch` du renouvellement.
2. `/auth/refresh` répond, `/auth/me` muet : même résultat à 30 s.
3. Réponse à 40 s, réussie : la requête suivante aboutit, **un seul** appel à `/auth/refresh` en tout.
4. Réponse à 40 s, refusée (401), sans autre requête : l'erreur à 30 s, puis la session se termine. La même sous `restoreHold` : l'erreur, et rien d'autre. La fin de session seule est déjà verte aujourd'hui ; c'est l'erreur à 30 s qui rougit.
5. Une seconde requête partie à 35 s jette `SESSION_RENEWAL_TIMEOUT` à 65 s, sans second renouvellement.
6. Un cas d'écran, à la fenêtre de règlement d'une facture : l'appel jette ce code ; la fenêtre reste ouverte, la saisie aussi, et le message paraît. Et `group-settlement.test.ts`, à côté des cas `TIMEOUT` (`:621`, `:669`, `:673`, inchangés) : le règlement qui jette ce code rend `payment-refused`, non `unconfirmed`. Le cas d'écran est un **témoin**, déjà vert avant le correctif (l'appel simulé jette le code neuf, qu'`isSettlementOutcomeUnknown` lit déjà « connu ») ; le rouge vient des tests 1 et de `group-settlement.test.ts`.
7. `hydrate()` : premier `/auth/me` muet, puis en-têtes reçus et corps muet, puis renouvellement muet : la promesse se termine, bandeau posé.
8. Témoins, **inchangés** : tout le fichier existant, dont `:276` (refus), `:356` (corps sans `expiresIn`) et `:604` (coupure réseau, qui déconnecte toujours).

**Montage des tests** :

- `refreshPromise` est un état du module et passe d'un test à l'autre : chaque test résout sa promesse retenue avant de finir.
- Le `fetch` simulé du premier `/auth/me` de `hydrate()`, et son `json()`, doivent écouter le `signal`, sinon le cas 7 ne peut pas passer.
- Poser l'attente du rejet (`expect(…).rejects`) **avant** d'avancer l'horloge, sinon le rejet passe pour non traité.
- `auth.svelte.test.ts:152` attend les options exactes `{ credentials: 'include' }` : l'adapter au `signal`. `:209-211` ne compare que les adresses.
- Dans ce fichier, `apiHealth` est le vrai : bandeau allumé, il appelle le `fetch` simulé (`/health`) toutes les 5 secondes. Répondre selon l'adresse, et appeler `clearDegraded()` en fin de test.

**Manuel** : `premiers-pas.tex`, règles de la session (vers `:40`), ajouter : « Si Kesh ne répond pas pendant plus de 30~secondes au moment de prolonger la session, l'écran le dit et garde votre saisie. Attendez un peu avant de réessayer, sans recharger la page. Si Kesh ne répond toujours pas, la session peut se fermer~: la saisie est alors perdue. Si la page de Kesh s'affiche mais que le serveur ne répond plus, l'écran de connexion paraît après une minute au plus. » Ne pas promettre que la session survit à toute panne.

## § 2 — #903 : l'inactivité s'annonce parfois « session expirée »

**Défaut.** `closeSession` (`S/session-idle.svelte.ts:400`) attend la déconnexion jusqu'à deux secondes avant de mener à `/login?reason=idle`. Une requête qui reçoit un 401 dans cet intervalle passe par `refreshTokens`, puis `expireSession`, qui mène à `/login?reason=session_expired` : mauvais motif.

**Correctif.** Un drapeau `idleClosing` dans `authState`, à côté de `restoreHold`.

- Posé par `closeSession` **dès son début** ; remis à faux par `sessionIdle.start()`. `clearSession` ne l'efface pas : la course reviendrait entre l'effacement et la navigation.
- `sharedRefresh` : drapeau posé, elle rend `false` **sans lancer** de renouvellement. Placée là, la garde couvre les requêtes et `tryRefresh`. Un renouvellement déjà en vol n'est pas interrompu.
- `doRefresh` : après la réponse de `/auth/refresh`, drapeau posé, elle s'arrête et rend **`false`**, sans relire `/auth/me` ni appeler `authState.login()`. Sans cela, `login()` rendrait un utilisateur à l'état effacé ; la coque racine relancerait `sessionIdle.start()` (`routes/+layout.svelte:48-57`), qui remettrait le drapeau à faux. Recontrôler de même juste avant `login()`, après la réponse de `/auth/me`. Avec `true`, la requête serait rejouée, écriture comprise, pendant la fermeture.
- `expireSession` depuis le chemin 401 : jamais si le drapeau est posé, à lire dans la suite `fin` du § 1 (`&& !authState.idleClosing`), donc après le renouvellement, à temps comme en retard. La requête échoue en `UNAUTHENTICATED`.
- L'appel direct d'`expireSession` par `AdminRestorePanel` ne change pas.

**Tests rouges.** `session-idle.svelte.test.ts` remplace `api-client` et `auth.svelte` par des simulacres : les deux moitiés se testent séparément.

- `session-idle.svelte.test.ts` : le drapeau est posé avant la réponse de la déconnexion, et `start()` le remet à faux. Ajouter le membre au simulacre d'`authState`.
- `api-client.test.ts`, drapeau posé : un 401 ne lance aucun `/auth/refresh` et ne redirige pas ; un renouvellement déjà en vol qui réussit n'appelle ni `/auth/me` ni `login()`, et la requête n'est **pas rejouée** ; un renouvellement en vol qui échoue ne redirige pas. Témoin : drapeau à faux, `session_expired` inchangé.

**Manuel** : rien, `premiers-pas.tex:37` décrit déjà le bon message.

## Critères d'acceptation

1. **AC-1 (#2288)** : aucune requête n'attend plus de 30 secondes le renouvellement de la session ; l'écran dit que Kesh ne répond pas.
2. **AC-2 (#2288)** : ce délai dépassé ne déconnecte pas ; l'écran prend sa branche d'erreur ordinaire, non celle de l'issue inconnue, et garde la saisie, gestes d'argent et d'envoi compris. Excepté : la relecture d'une facture par la perte du rapprochement, qui dit encore « non confirmé » (angles morts).
3. **AC-3 (#2288)** : l'application n'abandonne jamais un renouvellement en vol et n'en lance pas un second pendant qu'il vit.
4. **AC-4 (#2288)** : une réponse tardive a le même effet qu'aujourd'hui : réussie, elle sert ; échouée, elle termine la session.
5. **AC-5 (#2288)** : la restauration de l'identité au démarrage se termine en une minute au plus, serveur muet compris.
6. **AC-6 (#2288)** : réponse à temps, aucun comportement ne change ; les tests existants du renouvellement passent sans modification, hors ceux des options du premier `/auth/me`.
7. **AC-7 (#903)** : une requête refusée **pendant** la fermeture pour inactivité mène au message d'inactivité ; aucun renouvellement ne part et aucune requête n'est rejouée pendant ce temps.
8. **AC-8** : chaque issue a son commit et son test, vu rouge avant le correctif ; la phrase de manuel est écrite, sans PDF commité.

## Recoupements

- **120-5a** : aucun fichier de production commun.
- `crates/kesh-api/src/routes/auth.rs` n'est **pas** modifié. Si la revue conclut qu'il faut toucher à la rotation, § 1 sort du lot ; § 2 reste.

## Tâches

- [x] T1 — § 1.
- [x] T2 — § 2.
- [x] T3 — Doc-comments de `doRefresh`, `sharedRefresh`, `refreshTokens` et `tryRefresh` : dire que l'attente est bornée, non le renouvellement, et pourquoi.
- [x] T4 — Manuel : la phrase du § 1. Aucune clé i18n neuve.
- [ ] T5 — Recette visuelle : bandeau et message pendant un renouvellement muet, saisie gardée ; écran de connexion après un démarrage muet. Rendre `/health` muet aussi : s'il répond, le bandeau s'efface en 5 secondes environ.
- [ ] T6 — Gate frontend et `textes_coherents` : **verts**. Reste l'E2E complet, au dernier commit de code.

## Notes de version (à reprendre au CHANGELOG)

- Quand Kesh ne répond pas au moment de prolonger la session, l'écran le dit après 30 secondes et garde la saisie, au lieu d'attendre sans fin (#2288).
- Une requête refusée pendant la fermeture pour inactivité n'annonce plus une session expirée : le message d'inactivité paraît (#903).

## Angles morts assumés

Aucun ne fausse les comptes ni les données. **Existent déjà aujourd'hui, inchangés** :

- Une coupure réseau ou un `5xx` au renouvellement déconnecte, saisie perdue.
- Si le serveur a changé le jeton et que sa réponse se perd (coupure, `500` au moment d'enregistrer, `502` ou `504` d'un serveur mandataire), l'ancien jeton est représenté par l'écran de connexion. Plus de 30 secondes après le changement, cela ferme toutes les sessions du compte.
- Recharger ou fermer la page pendant un renouvellement lent a le même effet. Le message du § 1 peut y inviter : le manuel le déconseille.
- Deux onglets qui renouvellent ensemble : le second est refusé et revient à la connexion (`securite.tex:34`).
- « Se déconnecter » attend sans fin un serveur muet : #2321.
- L'échéance de 30 secondes des requêtes ordinaires s'arrête aux en-têtes : une réponse dont le corps ne vient pas laisse encore l'écran en attente (#2322). Le premier `/auth/me` du démarrage, lui, est couvert jusqu'au corps.

**Nés de l'attente bornée** :

- Après le message « Kesh ne répond pas », si le renouvellement finit par échouer, la session se termine et la saisie est perdue. Aujourd'hui, la même panne donne la même fin, sans message avant.
- Tant que le serveur reste muet, le renouvellement partagé n'est pas libéré : chaque requête échoue après 30 secondes, jusqu'à ce que le navigateur renonce ou que la page soit rechargée. L'issue demandait de le libérer ; c'est écarté pour la raison dite au § 1.
- Perte du rapprochement (`settleWithLoss`, `writeOffAfterPayment`) : l'échec de la **relecture** de la facture, quel qu'il soit, rend « non confirmé ». Un jeton expiré se découvre le plus souvent là : la fenêtre dit alors que Kesh ne peut pas confirmer, alors que rien n'est parti. C'est le sens prudent, la saisie reste et le bandeau est allumé ; tout échec de cette lecture le fait déjà.
- Si le renouvellement aboutit mais que `/auth/me` reste muet, la requête en cours échoue ; la suivante passe, avec les nouveaux cookies.
- Après un démarrage muet, l'écran de connexion paraît alors que la session peut vivre encore. Si le renouvellement aboutit en retard, l'identité est remplie, mais la page reste sur l'écran de connexion ; un rechargement rouvre l'application. Un onglet déjà ouvert qui relit son identité à la demande d'un autre peut y venir de même.
- Si une autre personne se connecte sur cet écran pendant que l'ancien renouvellement vit encore, sa réponse tardive peut remettre les cookies et l'identité du premier compte. Ne pas appeler `login()` dans ce cas serait pire : l'écran nommerait une personne et les cookies une autre.

**Du § 2** :

- Pendant les deux secondes au plus de la fermeture, une requête refusée jette « Session expirée » : un écran peut l'afficher un instant, avant le message d'inactivité.
- Si une session « Rester connecté » s'ouvre dans un autre onglet pendant ces deux secondes, et qu'une requête est refusée dans celui-ci, puis son renouvellement aussi, l'écran de connexion peut donner le motif « session expirée » au lieu de l'inactivité. Aucune donnée n'est touchée.
- Si la page de connexion ne se charge pas après la fermeture (chargement interrompu à la main), une requête refusée dit « Session expirée » sans mener à la connexion ; la navigation suivante y mène.
- Une requête refusée juste **avant** le début de la fermeture, ou dans un autre onglet (le drapeau est propre à l'onglet), mène encore à « session expirée ».

## Questions au Project Lead

Aucune.

## Dev Agent Record

### Agent Model Used

Opus 5.6 (mode « écrire d'abord »).

### Debug Log References

### Completion Notes List

- Tout a tourné sur le serveur d'exécution ; rien sur la station.
- **Rouges puis verts, commit par commit** (fichiers de test touchés) : `28601aaec` 16 échecs sur 276, `5a0107047` 276 verts ; `7d9f52afd` 8 sur 158, `0d9c4f341` 158 verts ; `53c6af08f` 1 sur 47, `021e96d83` 47 verts.
- **Mutations**, à la tête `c9b8dc783`, sur six fichiers de test (374 tests, verts avant et après) : 26 jouées, 26 rouges, aucune survivante ; `git diff` vide à la fin. Dont : `signal` posé sur le renouvellement, rejeu après le délai, partage libéré au délai, refus tardif sans suite, délai traité comme un refus par `hydrate()`, code `TIMEOUT`, `netRefusal` inchangé, chacune des gardes `idleClosing`, et les trois variantes de la levée du drapeau dans `hydrate()` (absente, à la réception du message, pour toute session).
- **Contrôles, même tête** : `check` 0 erreur, `lint-i18n-ownership`, Vitest entier (694 fichiers, 12 619 tests), `build` ; `textes_coherents`, `mcp_matrice_manuel` et `configuration_transmise` (124 tests) ; `kesh-db --lib le_manuel` (1 test) : verts.
- **N'a pas tourné** : E2E, recette visuelle (T5), `audit_route_registry` (aucun Rust ne change).
- Relevé des lecteurs du code et du statut refait à l'étape 0 par `grep` : aucun lecteur hors du tableau et de la passe 3 ; `netRefusal` reste le seul à modifier.
- **Écart 1, § 1, démarrage** : au délai dépassé, `tryRefresh` rend `null`, non `false`. `hydrate()` efface l'identité sur `false` ; or une connexion dans un autre onglet peut l'avoir rétablie pendant l'attente. Avec `false`, le délai aurait effacé une identité valide, ce qui n'arrive pas aujourd'hui. `null` n'efface rien de plus ; un refus reçu à temps garde son effet.
- **Écart 2, § 2** : `authState.login()` lève aussi `idleClosing`, de même que `hydrate()` quand `/me` rend une session « Rester connecté » (revue P1, LOW-1). Une session « Rester connecté » ne démarre pas `sessionIdle` : un drapeau resté posé la priverait de tout renouvellement.
- `REQUEST_TIMEOUT_MS` est exportée, lue par `hydrate()`. Le message `error-timeout` garde un seul appel `i18nMsg` (fonction `timeoutMessage`) : le compteur de `i18n-keys.test.ts` n'a pas bougé.
- Témoins, verts dès le commit de tests : fenêtre de règlement, `unknown-outcome.test.ts`, réponse à 29 s, réponse à temps de `hydrate()`, `session_expired` sans drapeau, `stop()` seul.

### File List

- `frontend/src/lib/shared/utils/api-client.ts`, `api-client.test.ts`, `api-error.ts`, `unknown-outcome.test.ts`
- `frontend/src/lib/app/stores/auth.svelte.ts`, `auth.svelte.test.ts`, `session-idle.svelte.ts`, `session-idle.svelte.test.ts`
- `frontend/src/lib/features/reconciliation/group-settlement.ts`, `group-settlement.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/invoice-settlements-page.test.ts`
- `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex`

## Change Log

| Date | Auteur | Changement |
|---|---|---|
| 2026-12-28 | Opus 5.6 | Rédaction de la 120-5, prémisses lues au code (`35b3704f0`). Six issues retenues : #2288, #903, #1881, #2176, #2205, #1882. Sortie du lot : #1888, question au Project Lead. Aucune déjà corrigée. |
| 2026-12-28 | Opus 5.6 | Validation, passe 1 (complète) sur la 120-5 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 11 LOW. Fiche coupée en 120-5a et 120-5b. Ici, § 1 ramené à la forme minimale : seule l'attente est bornée. M1, L1 et L8 (pour le `5xx`) tombent avec la règle retirée, « injoignable ne déconnecte pas » ; L2, L3 et L4 deviennent des angles morts ; L5 aussi, son remède étant écarté (raison à l'angle mort) ; L6, L7, L9 et L10 corrigés. |
| 2026-12-28 | Opus 5.6 | Validation, passe 2 (complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW, tous remédiés après relecture au code : M1 (code distinct `SESSION_RENEWAL_TIMEOUT`, lecteurs du code et du statut relevés, `netRefusal` du rapprochement à adapter, angle mort retiré), L1 (fin de session accrochée au renouvellement, une seule règle), L2 à L7 selon leurs remèdes. |
| 2026-12-28 | Opus 5.6 | Validation, passe 3 (ciblée sur la remédiation de la passe 2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, reportés à l'étape 0 du développement : L1 en angle mort, excepté à l'AC-2 ; L2, phrase de manuel précisée ; L3, `rate-lookup.ts` ajouté au relevé, cas d'écran du test 6 déclaré témoin. Validation terminée. |
| 2026-12-28 | Opus 5.6 | Développement, code et tests écrits sans compilation (mode « écrire d'abord ») : § 1 et § 2, manuel. Deux écarts à la fiche, au Dev Agent Record. |
| 2026-12-28 | Opus 5.6 | Revue de code, passe 1 (complète, tête `e5553bc65`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW. L1 corrigé avec son test (`hydrate()` lève le drapeau pour une session « Rester connecté »), son angle mort retiré ; L2, phrase du manuel ; L3, angle mort, et la réussite tardive au démarrage ; L4, commentaire. L5 (`logout()` sans échéance), antérieur et hors du lot, laissé à l'orchestrateur. Rien compilé ni exécuté. |
| 2026-12-28 | Opus 5.6 | Revue de code, passe 2 (ciblée sur la remédiation de la passe 1, Haiku) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (R2-1), écrit aux angles morts, sans code. Boucle de revue terminée. Rien compilé ni exécuté à ce stade. |
| 2026-12-28 | Opus 5.6 | Exécution sur le serveur : rouges et verts prouvés commit par commit, 26 mutations sur 26 rouges, contrôles du frontend et gardes du manuel verts à `c9b8dc783`. Angles morts : #2321 et #2322 citées. Aucun code changé. Restent l'E2E et la recette visuelle. |
