# Story 106-6 : un champ de date refusé s'affiche en clair, non « Erreur serveur (422) »

Status: drafted

*Fiche rédigée le 2026-12-16 (Sonnet 5.5), branche `epic/106-corrections-bugs`, après la clôture de la 106-4 et la fiche de la 106-5 (mêmes pages). Issue **#950** (bug, P3, milestone v0.27.0). Toutes les lignes citées sont lues dans ce worktree le 2026-12-16.*

## Questions ouvertes pour Guy (recommandation de la fiche, rien n'est tranché)

- **Q1. Les bornes des champs de date.** Les trois champs (`Début`, `Fin` des comptes analytiques ; `Date d'exécution souhaitée` des lots) reçoivent `min="1900-01-01"` et `max="9999-12-31"`. *Recommandation : ces bornes.* Le 422 vient d'une année que le contrôle de date du navigateur laisse saisir à six chiffres (voir *Le constat*) ; `9999-12-31` est aussi la limite d'une colonne `DATE` de MariaDB. `1900` écarte les années saisies par erreur (`0026`). Une autre borne basse (2000, ou l'exercice ouvert) est une affaire de produit.
- **Q2. Corriger aussi le serveur ?** La vraie cause est que ces routes lisent leur corps par l'extracteur `Json` natif d'Axum, qui rend un **422 en texte brut, en anglais** ; la règle d'`extractors.rs:14-17` (tout rejet du corps → `400 VALIDATION_ERROR` en JSON) n'y est pas appliquée. Les appliquer à ces deux routes (puis à toutes) ferait passer ce refus de 422 à 400 : **changement de contrat de l'API**, ⚠️ et `b` avant la 1.0 (§ *Versions de l'API*), hors du périmètre de l'issue (« api-client.ts et deux pages »). *Recommandation : ne pas le faire ici* ; la fiche règle l'affichage côté client, pour tous les appels. Si Guy veut la correction du serveur, c'est une autre story, une issue (à ouvrir par l'orchestrateur).

## Le constat, relu au code

- Les deux formulaires ont un `<input type="date">` **nu**, sans `min`, `max` ni `required` : `settings/projects/+page.svelte:227` (`fStartDate`), `:231` (`fEndDate`) ; `payment-batches/+page.svelte:280` (`fExecutionDate`). Aucun des trois formulaires n'a `novalidate` (grep), et les deux envoient par un `type="submit"` (`payment-batches/+page.svelte:353`, `projects/+page.svelte:239`) : la validation native du navigateur s'exécute donc avant `onsubmit`.
- Un corps que le serveur ne sait pas lire (date hors de la plage de `NaiveDate`, ou date vide pour `requested_execution_date: NaiveDate`, `routes/payment_batches.rs:90`) est rejeté par l'extracteur natif : `Json(body): Json<CreateProjectBody>` (`routes/projects.rs:218`, `:271`), `Json(req): Json<CreatePaymentBatchRequest>` (`routes/payment_batches.rs:303`). Axum répond **422, `Content-Type: text/plain`** : ce n'est pas du JSON.
- `parseErrorResponse` (`frontend/src/lib/shared/utils/api-client.ts:308-338`) tente `res.json()` ; sur échec (`:311-318`), ou quand le JSON n'a pas la forme `{ error: {…} }` (`:331-337`), ou quand `error.message` manque (`:328`), elle rend `serverStatusMessage(res.status)` (`:296-298`) : « Erreur serveur (422) », clé `error-server-status` (`fr-CH/messages.ftl:2973`).
- Les pages affichent ce texte tel quel : `projects/+page.svelte:127-129` (`formError = err.message`), `payment-batches/+page.svelte:226` et `:214` (`formError = err.message`, `data-testid="payment-batch-form-error"`, `:350`). Les lignes citées par l'issue (`:224,228`, `:164`) ont dérivé ; le symptôme est le même.
- **Tout appel dont le corps est rejeté par un `Json` natif** a le même symptôme : la correction de `parseErrorResponse` les couvre tous (voir *Revue de l'ensemble des messages*).

## Décisions de conception

- **D1. `parseErrorResponse` ne lit jamais le corps texte.** La piste de l'issue (« lire le corps texte ») est écartée : le texte d'Axum est un message technique **en anglais** (« Failed to deserialize the JSON body… »), non traduit, qui nomme un type interne ; l'afficher viole « un message en clair » et la règle « traduit à la source » (story 28-2). À la place, **un statut 422 sans corps JSON décrit** produit un message traduit neuf, `error-unprocessable` (espace de noms global `error-*`, autorisé partout par `scripts/lint-i18n-ownership.js`) : « Une valeur saisie est refusée, par exemple une date hors des limites. Vérifiez les champs du formulaire. » (de, it, en : traduits de même).
- **D2. Un seul site `i18nMsg`.** Le remplacement se fait dans le helper existant (`serverStatusMessage`, renommé `statusMessage`) : si `status === 422` → `error-unprocessable`, sinon `error-server-status`. Les trois sorties de `parseErrorResponse` qui l'appellent (`:314`, `:328`, `:335`) en bénéficient sans duplication (DRY). Un 422 JSON **avec** `error.message` (refus métier du serveur, par exemple `REMINDER_SENT_BEFORE_LAST`, `errors.rs:3195-3302`) garde son message, inchangé.
- **D3. Les trois champs prennent `min` et `max`** (Q1), **et le champ de la date d'exécution devient `required`** (une date vide est l'autre cause du 422 : `fExecutionDate` effacé par l'utilisateur est envoyé `""`). Les deux dates des comptes analytiques restent facultatives. Le navigateur affiche lui-même, dans sa langue, le refus d'une valeur hors bornes : **aucun message de la page à ajouter**, aucun libellé neuf.
- **D4. Cas rares écrits, non codés** (décision de Guy du 2026-12-04) : un navigateur qui ne fait pas la validation native (anciens navigateurs, envoi par script) retombe sur le message de D1, ce qui suffit ; aucune validation de date dupliquée dans les pages.
- **D5. Ce qui ne change pas** : un `401` est géré avant `parseErrorResponse` ; `503` et `504` gardent « Erreur serveur (503/504) » (le manuel cite « Erreur serveur (504) », `factures-fournisseurs-et-paiements.tex:1015`) ; le 400 JSON de la plage inversée (« La date de début est postérieure à la date de fin. », `routes/projects.rs:131-140`) garde son texte.

## Critères d'acceptation

1. **AC1** Une réponse **422 non JSON** à un appel `apiClient` rend une `ApiError` `{ code: 'UNKNOWN_ERROR', status: 422, message: <error-unprocessable> }`, et le message est celui du catalogue chargé (test avec le catalogue allemand, comme `api-client.test.ts:683-691`).
2. **AC2** Une réponse 422 JSON sans `error` (`{ autre: 1 }`) ou avec `{ error: { code: 'X' } }` sans message rend le même message (D2) ; le `code` reste celui du corps quand il existe.
3. **AC3** Une réponse 422 JSON **avec** `error.message` garde exactement ce message (non-régression).
4. **AC4** Toute réponse non JSON d'un **autre** statut (502, 503, 504) rend encore « Erreur serveur (<statut>) » (non-régression : le message du 422 ne s'applique pas aux autres statuts).
5. **AC5** Le corps texte du 422 n'apparaît **jamais** dans le message (test : corps `Failed to deserialize the JSON body…`, la chaîne est absente du message).
6. **AC6** Formulaire du compte analytique : `Début` et `Fin` portent `min="1900-01-01"` et `max="9999-12-31"`, restent non obligatoires ; si `createProject`/`updateProject` rejettent avec l'`ApiError` de l'AC1, `project-form-error` affiche `error-unprocessable`, jamais « Erreur serveur (422) ».
7. **AC7** Formulaire du lot : le champ de date d'exécution (`data-testid` neuf `payment-batch-execution-date`) porte `min`, `max` et `required` ; si `createPaymentBatch` rejette de même, `payment-batch-form-error` affiche `error-unprocessable`, et la page revient à l'état `saisie` (formulaire modifiable, la saisie gardée).
8. **AC8** Les quatre catalogues portent `error-unprocessable` ; le garde i18n (`i18n-keys.test.ts`) et `npm run lint-i18n-ownership` passent.

## Revue de l'ensemble des messages (le motif à `api-client.ts` est partagé)

- **Inventaire clos des sites qui reçoivent un 422 non JSON** : tout handler dont l'extracteur est un `Json<…>` natif. Le message change **pour eux tous**, de « Erreur serveur (422) » à `error-unprocessable` : c'est voulu, un 422 texte n'est jamais une erreur du serveur. Le relevé se fait par `grep -rn "Json(.*): Json<" crates/kesh-api/src/routes`, **à joindre au Dev Agent Record** avec le nombre de sites ; on **ne** les corrige pas un par un.
- **Tests existants de messages d'erreur** à relire (aucun ne doit changer) : `api-client.test.ts:659` (502), `:683-711` (trois cas de repli, statut 502), `api-client-degraded-503.test.ts`, `api-client-long-operation.test.ts` ; `grep -rn "Erreur serveur (4" frontend/src` doit rester **vide** hors de ce chantier (sonde positive préalable : le grep doit d'abord retrouver `Erreur serveur (502)`).
- **Recoupements, relus le 2026-12-16 dans les deux worktrees** (`/home/gcorbaz/devel/kesh-e105` et `/home/gcorbaz/devel/kesh-e106`) : aucune fiche des Epics 105 et 106 ne prévoit de modifier `api-client.ts` (`grep -n "api-client"` dans `105-1` à `105-5` et `106-1` à `106-5` : seules des mentions de lecture, « un 401 est géré par `api-client` », et, à `105-4:178`, la 106-6 elle-même ; `epic-105-deploiement-motifs-101.md` et `epic-106-corrections-bugs.md` : idem). **Les stories 105-6 à 105-10 et 106-7 à 106-10 n'ont pas encore de fiche** (`backlog`) : leur kickoff ne les place pas sur `api-client.ts`, mais à la rédaction de chacune, `grep -n "api-client"` à refaire. Les stories closes (106-3, 106-4, 105-2) ne l'ont pas modifié.
- **Effet à connaître, signalé par la 105-4 (`105-4…md:178`)** : « quand la 106-6 lira le corps texte d'un refus, un échec de lecture dont le serveur répond du texte affichera ce texte ». **Cette fiche ne lit pas le corps texte (D1)** : l'effet ne se produit pas ; la 105-4 n'a rien à adapter.
- **Pages communes** : `payment-batches/+page.svelte` (106-4 close, 105-4 : `loadAll`, avis de chargement ; ici le champ `:280` et le test `data-testid`), `settings/projects/+page.svelte` (106-5 : désactivation des boutons, relecture après 409 ; ici `:227,:231`). **Ordre de l'epic : 106-4, 106-5, 106-6.** La 106-6 se développe après la clôture de la 106-5 ; elle rebase sur elle. Recoupement avec l'Epic 101 (tableau commun, `SortHead`) : le second arrivé dans `main` résout, en gardant les deux intentions.

## Tests — un test rouge d'abord, puis les mutations

- **T1 (rouge sur la branche)** `frontend/src/lib/shared/utils/api-client.test.ts` : AC1 à AC5, dans le `describe` du repli traduit (modèle `:683-711`, helper `mockNonJsonResponse(422)`, `mockResponse(422, {...})`).
- **T2** `frontend/src/routes/(app)/settings/projects/projects-page.test.ts` : AC6 (attributs `min`/`max` des deux champs, absence de `required`, affichage du message sur rejet 422).
- **T3** `frontend/src/routes/(app)/payment-batches/payment-batches-dates-page.test.ts` (ou `payment-batches-page.test.ts`) : AC7. Pas de spec E2E : la seule branche neuve est un texte et trois attributs, couverts au niveau du composant ; un E2E devrait saisir une date à six chiffres dans un `<input type="date">`, ce que le harnais ne sait pas faire de façon stable (angle mort assumé, vérifié à la recette visuelle).
- **Mutations** (chacune doit faire rougir le test nommé ; **après `cp`/`mv`, `touch` le fichier**) :
  - **M1** supprimer la branche `status === 422` de `statusMessage` → T1 (AC1) rouge.
  - **M2** appliquer `error-unprocessable` à tout statut non JSON → T1 (AC4) rouge.
  - **M3** faire lire le corps texte dans le message → T1 (AC5) rouge.
  - **M4** retirer `max` d'un champ de date de la page des projets → T2 rouge ; **M5** retirer `min` de l'un d'eux → T2 rouge ; **M6** retirer `required` du champ de la date d'exécution → T3 rouge ; **M7** retirer `min` ou `max` de ce champ → T3 rouge.
  - **M8** retirer `error-unprocessable` d'un catalogue (de-CH) → le garde i18n rouge.

## Tâches et modules

- [ ] **T1** Tests rouges de `api-client.test.ts` (AC1-AC5) ; **T2**, **T3** tests de pages (AC6, AC7), rouges.
- [ ] **T4** `api-client.ts` : `statusMessage` (D2), docstring de `serverStatusMessage` et de `parseErrorResponse` mises à jour (« les trois cas », « un 422 sans corps JSON est traduit, jamais lu »).
- [ ] **T5** `settings/projects/+page.svelte` (`:227`, `:231`) et `payment-batches/+page.svelte` (`:280`, `data-testid`) : attributs de D3.
- [ ] **T6** Catalogues `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` : `error-unprocessable`, à côté de `error-server-status` ; `i18n-keys.test.ts` : `sitesTotal` **recompté par la garde** (un site d'appel en plus, `api-client.ts` ne change pas de nombre de sites si le helper reste unique : le recomptage décide, non cette fiche) ; commentaire daté de la hausse.
- [ ] **T7** **Manuel** (ci-dessous). **T8** Inventaire de la revue (grep, au Dev Agent Record). **T9** Recette visuelle : captures de chaque état (champ hors bornes, message de 422 dans chacune des deux pages), base de démonstration, thème clair, dans `kesh-gate-logs/`. **T10** Gates : ciblé en cours de boucle (`npm run test:unit` des fichiers touchés, `npm run lint-i18n-ownership`), complet avant push.
- **Modules touchés** : frontend `lib/shared/utils`, frontend routes `settings/projects`, frontend routes `payment-batches`, `kesh-i18n` : **4, sous le plafond de cinq.** Aucun fichier Rust, aucune migration.

## Manuel (`docs/manual/fr/chapitres/utilisateur/`, `.tex` seulement)

*Une règle s'écrit une fois ; ailleurs on renvoie (consigne de Guy du 2026-12-15).* Règles visibles :
1. **La règle générale, écrite une seule fois** dans `factures-fournisseurs-et-paiements.tex`, avec la règle de la date d'exécution du lot (section `\label{sec:paiements-fournisseurs}`, `:661`, ou le chapitre qui porte `keshregles` du lot) : *la date d'exécution est obligatoire ; elle va de 1900 à 9999 ; hors de ces bornes ou vide, le navigateur refuse l'envoi et le dit ; si un refus du serveur n'est pas décrit, Kesh affiche « Une valeur saisie est refusée… » (texte exact du catalogue fr-CH)*. Un `keshrefus` ou une puce `keshregles`, selon la structure de la section, numéro `% R…` **libre à la tête de la branche** (relu au développement : la 106-5 prend R070 à R073 dans le chapitre voisin ; ne pas les réutiliser).
2. **Comptes analytiques** (`comptabilite-analytique.tex:33`, puce *Début et Fin*) : **une demi-phrase** « de 1900 à 9999 ; hors de ces dates, voir \S\ref{…} pour le refus », par renvoi à la règle 1, sans recopier le message. Les lignes existantes (R004 à R006) ne changent pas.
3. **Rien dans `depannage.tex` ni `mise-a-jour-de-kesh.tex`** : pas de rupture de contrat, pas de ⚠️.
4. Le manuel est vérifié contre le code, **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ; la chaîne « Erreur serveur (422) » ne figure dans aucun manuel (grep fait le 2026-12-16 : seules les occurrences « Erreur serveur (504) » et « Erreur serveur » de `depannage.tex:89`, sans lien).

## Notes de version (pour l'assemblage du `CHANGELOG.md`, numéro de release seulement)

*Pas de ⚠️ : aucune rupture de contrat (Q2 non retenue). v0.27.0 si l'epic est prêt avant la coupure, sinon la suivante (numéros provisoires).* « Comptes analytiques et lots de paiement : une date refusée ne s'affiche plus « Erreur serveur (422) ». Les champs de date refusent d'emblée une année hors de 1900 à 9999 (et la date d'exécution d'un lot ne peut plus rester vide) ; si le serveur refuse tout de même une valeur, Kesh le dit en clair dans la langue de l'interface (#950). »

## Ressources et gates

Pas de base ni de migration. Gate ciblé : `npm run test:unit` des trois fichiers de test, `npm run lint-i18n-ownership`, `npm run check` ; gate complet avant push (`cargo fmt`, `clippy`, `scripts/test-fast.sh` : le catalogue i18n est lu par `kesh-i18n`), E2E complet au dernier commit de code.

## Change Log

- 2026-12-16 — Fiche rédigée (`bmad-create-story`, Sonnet 5.5) : constat relu au code (la lecture du corps texte proposée par l'issue est écartée, D1), Q1 et Q2 posées à Guy. Statut `drafted` ; validation adversariale à suivre.
