# Story 120-5b : la session (lot de 2 bugs)

Status: draft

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
| 1 | #2288 | P2 | `A`, `S/auth.svelte.ts` |
| 2 | #903 | P4 | `A`, `S/auth.svelte.ts`, `S/session-idle.svelte.ts` |

**Module touché : un** (session et client d'API).

## § 1 — #2288 : l'écran attend sans fin un serveur muet

**Défaut.** Quand une requête reçoit un 401, elle attend `refreshTokens` (`A:233`), qui attend `doRefresh` (`A:115`) : deux `fetch` sans échéance, `/auth/refresh` puis `/auth/me`. Un serveur qui accepte la connexion sans répondre laisse l'écran en attente, et avec lui toutes les requêtes suivantes, qui partagent ce renouvellement. Au démarrage, `hydrate()` (`S/auth.svelte.ts`) attend de même, d'abord son propre `/auth/me`, puis `tryRefresh` : la page reste blanche.

### Pourquoi ne pas abandonner le renouvellement, comme l'issue le suggère

L'issue demande qu'à l'échéance le renouvellement compte comme échoué et qu'une requête suivante réessaie. **C'est dangereux.** Le serveur change le jeton à chaque renouvellement. S'il a traité la demande sans que la réponse arrive, le navigateur garde l'ancien jeton. Présenté de nouveau plus de 30 secondes après (`ROTATION_GRACE_SECS`, `crates/kesh-api/src/routes/auth.rs:676`), ce jeton passe pour volé, et le serveur **ferme toutes les sessions du compte** (`docs/api-external.md:4243`).

On borne donc **l'attente**, jamais le renouvellement.

### Correctif

1. **Requêtes** (`refreshTokens`). Attendre `sharedRefresh()` 30 secondes au plus (`REQUEST_TIMEOUT_MS`), par une course avec un minuteur, levé dans un `finally`.
   - Réponse à temps : **rien ne change**, succès comme échec, sous `restoreHold` ou non.
   - Délai dépassé : `apiHealth.setDegraded()`, et la requête jette l'erreur `TIMEOUT` existante (« Le serveur ne répond pas. Réessayez ultérieurement. »). Ni effacement de la session, ni redirection, donc la saisie reste.
2. **Le renouvellement continue**, sous le même partage (`refreshPromise`). Aucun `signal`, aucun second envoi tant qu'il vit : la requête suivante attend le même, 30 secondes au plus elle aussi.
3. **Sa réponse tardive a le même effet qu'aujourd'hui** :
   - réussi, les cookies sont posés et la requête suivante aboutit ;
   - échoué, la session se termine comme aujourd'hui (`expireSession`, sauf `restoreHold`), même si plus personne n'attend. À l'expiration de son délai, `refreshTokens` laisse donc une suite sur la promesse partagée. Sans elle, l'ancien jeton serait représenté au clic suivant, à un moment quelconque : c'est le cas dangereux ci-dessus, que l'on aurait élargi.
4. **Démarrage** (`S/auth.svelte.ts`).
   - `tryRefresh` a la même attente bornée ; dépassée, elle pose le bandeau et rend `false`. L'échec tardif n'y a pas de suite : ce chemin ne redirige jamais.
   - Le premier `/auth/me` de `hydrate()` reçoit un `AbortController` et un minuteur de 30 secondes, **levé après la lecture du corps**. L'abandonner est sans danger : c'est une lecture. Le `catch` existant pose déjà le bandeau et garde l'identité (#347).
   - Le démarrage prend au plus une minute, puis l'écran de connexion paraît, avec le bandeau.

**Ce qui ne change pas, volontairement** : une coupure réseau ou un `5xx` au renouvellement déconnecte toujours ; `/auth/me` relu après un renouvellement n'a pas d'échéance propre, l'attente du point 1 le couvrant. Changer la première règle demanderait de décider quand représenter le jeton, contre le guide de l'API ; ce serait une autre story.

**Tests rouges** (`api-client.test.ts`, horloge simulée ; `auth.svelte.test.ts` pour `hydrate`) :

1. `/auth/refresh` muet : à 30 s, la requête jette `TIMEOUT` ; bandeau posé ; ni `clearSession`, ni redirection ; aucun `signal` n'est passé au `fetch` du renouvellement.
2. `/auth/refresh` répond, `/auth/me` muet : même résultat à 30 s.
3. Réponse à 40 s, réussie : la requête suivante aboutit, **un seul** appel à `/auth/refresh` en tout.
4. Réponse à 40 s, refusée (401), sans autre requête : la session se termine. La même sous `restoreHold` : rien.
5. Une seconde requête partie à 35 s jette `TIMEOUT` à 65 s, sans second renouvellement.
6. `hydrate()` : premier `/auth/me` muet, puis en-têtes reçus et corps muet, puis renouvellement muet : la promesse se termine, bandeau posé.
7. Témoins, **inchangés** : tout le fichier existant, dont `:276` (refus), `:356` (corps sans `expiresIn`) et `:604` (coupure réseau, qui déconnecte toujours).

**Montage des tests** :

- `refreshPromise` est un état du module et passe d'un test à l'autre : chaque test résout sa promesse retenue avant de finir.
- Le `fetch` simulé du premier `/auth/me` de `hydrate()`, et son `json()`, doivent écouter le `signal`, sinon le cas 6 ne peut pas passer.
- `auth.svelte.test.ts:152` et `:209-211` attendent les options exactes `{ credentials: 'include' }` : les adapter au `signal`.

**Manuel** : `premiers-pas.tex`, règles de la session (vers `:40`), ajouter : « Si Kesh ne répond pas pendant plus de 30~secondes au moment de prolonger la session, l'écran le dit et garde votre saisie. Attendez un peu avant de réessayer, sans recharger la page. » Ne pas promettre que la session survit à toute panne.

## § 2 — #903 : l'inactivité s'annonce parfois « session expirée »

**Défaut.** `closeSession` (`S/session-idle.svelte.ts:400`) attend la déconnexion jusqu'à deux secondes avant de mener à `/login?reason=idle`. Une requête qui reçoit un 401 dans cet intervalle passe par `refreshTokens`, puis `expireSession`, qui mène à `/login?reason=session_expired` : mauvais motif.

**Correctif.** Un drapeau `idleClosing` dans `authState`, à côté de `restoreHold`.

- Posé par `closeSession` **dès son début** ; remis à faux par `sessionIdle.start()`. `clearSession` ne l'efface pas : la course reviendrait entre l'effacement et la navigation.
- `sharedRefresh` : drapeau posé, elle rend `false` **sans lancer** de renouvellement. Placée là, la garde couvre les requêtes et `tryRefresh`. Un renouvellement déjà en vol n'est pas interrompu.
- `doRefresh` : après la réponse de `/auth/refresh`, drapeau posé, elle s'arrête, sans relire `/auth/me` ni appeler `authState.login()`. Sans cela, `login()` rendrait un utilisateur à l'état effacé ; la coque racine relancerait `sessionIdle.start()` (`routes/+layout.svelte:48-57`), qui remettrait le drapeau à faux. Recontrôler de même juste avant `login()`, après la réponse de `/auth/me`.
- `expireSession` depuis le chemin 401 : jamais si le drapeau est posé, à relire **après** l'attente, et aussi dans la suite tardive du § 1. La requête échoue en `UNAUTHENTICATED`.
- L'appel direct d'`expireSession` par `AdminRestorePanel` ne change pas.

**Tests rouges.** `session-idle.svelte.test.ts` remplace `api-client` et `auth.svelte` par des simulacres : les deux moitiés se testent séparément.

- `session-idle.svelte.test.ts` : le drapeau est posé avant la réponse de la déconnexion, et `start()` le remet à faux. Ajouter le membre au simulacre d'`authState`.
- `api-client.test.ts`, drapeau posé : un 401 ne lance aucun `/auth/refresh` et ne redirige pas ; un renouvellement déjà en vol qui réussit n'appelle ni `/auth/me` ni `login()` ; un renouvellement en vol qui échoue ne redirige pas. Témoin : drapeau à faux, `session_expired` inchangé.

**Manuel** : rien, `premiers-pas.tex:37` décrit déjà le bon message.

## Critères d'acceptation

1. **AC-1 (#2288)** : aucune requête n'attend plus de 30 secondes le renouvellement de la session ; l'écran dit que Kesh ne répond pas.
2. **AC-2 (#2288)** : ce délai dépassé ne déconnecte pas et n'efface pas la saisie.
3. **AC-3 (#2288)** : l'application n'abandonne jamais un renouvellement en vol et n'en lance pas un second pendant qu'il vit.
4. **AC-4 (#2288)** : une réponse tardive a le même effet qu'aujourd'hui : réussie, elle sert ; échouée, elle termine la session.
5. **AC-5 (#2288)** : le démarrage se termine en une minute au plus, serveur muet compris.
6. **AC-6 (#2288)** : réponse à temps, aucun comportement ne change ; les tests existants du renouvellement passent sans modification, hors ceux des options du premier `/auth/me`.
7. **AC-7 (#903)** : une fermeture pour inactivité mène toujours au message d'inactivité, et aucun renouvellement ne **part** pendant qu'elle se fait.
8. **AC-8** : chaque issue a son commit et son test, vu rouge avant le correctif ; la phrase de manuel est écrite, sans PDF commité.

## Recoupements

- **120-5a** : aucun fichier de production commun.
- `crates/kesh-api/src/routes/auth.rs` n'est **pas** modifié. Si la revue conclut qu'il faut toucher à la rotation, § 1 sort du lot ; § 2 reste.

## Tâches

- [ ] T1 — § 1 (un commit).
- [ ] T2 — § 2 (un commit).
- [ ] T3 — Doc-comments de `doRefresh`, `sharedRefresh`, `refreshTokens` et `tryRefresh` : dire que l'attente est bornée, non le renouvellement, et pourquoi.
- [ ] T4 — Manuel : la phrase du § 1. Aucune clé i18n neuve.
- [ ] T5 — Recette visuelle : bandeau et message pendant un renouvellement muet, saisie gardée ; écran de connexion après un démarrage muet.
- [ ] T6 — Gate frontend et `textes_coherents`, puis E2E complet au dernier commit de code.

## Notes de version (à reprendre au CHANGELOG)

- Quand Kesh ne répond pas au moment de prolonger la session, l'écran le dit après 30 secondes et garde la saisie, au lieu d'attendre sans fin (#2288).
- Une session fermée pour inactivité le dit toujours, au lieu d'annoncer parfois une session expirée (#903).

## Angles morts assumés

Aucun ne fausse les comptes ni les données. **Existent déjà aujourd'hui, inchangés** :

- Une coupure réseau ou un `5xx` au renouvellement déconnecte, saisie perdue.
- Si le serveur a changé le jeton et que sa réponse se perd (coupure, `500` au moment d'enregistrer, `502` ou `504` d'un serveur mandataire), l'ancien jeton est représenté par l'écran de connexion. Plus de 30 secondes après le changement, cela ferme toutes les sessions du compte.
- Recharger ou fermer la page pendant un renouvellement lent a le même effet. Le message du § 1 peut y inviter : le manuel le déconseille.
- Deux onglets qui renouvellent ensemble : le second est refusé et revient à la connexion (`securite.tex:34`).

**Nés de l'attente bornée** :

- Après le message « Kesh ne répond pas », si le renouvellement finit par échouer, la session se termine et la saisie est perdue. Aujourd'hui, la même panne donne la même fin, sans message avant.
- Tant que le serveur reste muet, le renouvellement partagé n'est pas libéré : chaque requête échoue après 30 secondes, jusqu'à ce que le navigateur renonce ou que la page soit rechargée. L'issue demandait de le libérer ; c'est écarté pour la raison dite au § 1.
- Un enregistrement refusé en 401, puis sans renouvellement à temps, peut s'annoncer « issue inconnue », restauration comprise, alors que rien n'a été exécuté. C'est prudent : l'utilisateur vérifie.
- Si le renouvellement aboutit mais que `/auth/me` reste muet, la requête en cours échoue ; la suivante passe, avec les nouveaux cookies.
- Après un démarrage muet, l'écran de connexion paraît alors que la session peut vivre encore. Un onglet déjà ouvert qui relit son identité à la demande d'un autre peut y venir de même.
- Si une autre personne se connecte sur cet écran pendant que l'ancien renouvellement vit encore, sa réponse tardive peut remettre les cookies et l'identité du premier compte. Ne pas appeler `login()` dans ce cas serait pire : l'écran nommerait une personne et les cookies une autre.

## Questions au Project Lead

Aucune.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

| Date | Auteur | Changement |
|---|---|---|
| 2026-12-28 | Opus 5.6 | Rédaction de la 120-5, prémisses lues au code (`35b3704f0`). Six issues retenues : #2288, #903, #1881, #2176, #2205, #1882. Sortie du lot : #1888, question au Project Lead. Aucune déjà corrigée. |
| 2026-12-28 | Opus 5.6 | Validation, passe 1 (complète) sur la 120-5 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 11 LOW. Fiche coupée en 120-5a et 120-5b. Ici, § 1 ramené à la forme minimale : seule l'attente est bornée. M1, L1 et L8 (pour le `5xx`) tombent avec la règle retirée, « injoignable ne déconnecte pas » ; L2, L3 et L4 deviennent des angles morts ; L5 aussi, son remède étant écarté (raison à l'angle mort) ; L6, L7, L9 et L10 corrigés. |
