# Story 106-4 : la liste des lots de paiement se pagine, au-delà de cent lots rien ne disparaît (#906)

Status: drafted

*Fiche rédigée le 2026-12-16 (consignes `kesh-gate-logs/prompts/e105-106-fiche-commun.md`), branche `epic/106-corrections-bugs`, tête `9ae5b0276`. Issue #906 (bug, P3, relevé de la fiche v0174-correctifs, voisin de #888). Release visée : v0.27.0 si l'epic est prêt, sinon la suivante ; sans migration, contrat de l'API inchangé.*

## Intention

En tant que **comptable qui paie ses fournisseurs par pain.001**, je veux retrouver **tous** mes lots dans la liste, quel que soit leur nombre, sans que les plus anciens disparaissent en silence au-delà du centième.

## Prémisses (lues dans ce worktree)

- **Le défaut.** `reload()` appelle `listPaymentBatches({ limit: 100 })` et recopie `res.items` (`frontend/src/routes/(app)/payment-batches/+page.svelte:56-59`). Aucune page suivante n'est lue ; `res.total` est ignoré. Au lot n° 101, le plus ancien sort de la liste ; aucun message ne le dit. Les lots les plus anciens sont ceux dont une facture « retenue » ou un fichier « téléchargé, inconnu » se retrouve en cherchant dans la liste : la liste est le seul accès à un lot (la fiche d'une facture ne le nomme que pour un lot « Créé »).
- **Le serveur est déjà bon.** `list_payment_batches` (`crates/kesh-api/src/routes/payment_batches.rs:345-360`) borne `limit` à `[1, 200]` (défaut 50, l. 351), met `offset` à 0 s'il est négatif (l. 352) et rend `{ items, total, offset, limit }`. Le dépôt `payment_batches::list` (`crates/kesh-db/src/repositories/payment_batches.rs:1503-1526`) compte (`COUNT(*)`, scopé `company_id`) puis trie `ORDER BY created_at DESC, id DESC` : un ordre **total et stable** (l'`id` départage), donc des pages qui ne se chevauchent pas. **Aucun changement de serveur.** Le seul manque est un test : `payment_batches::list` n'a aucun test direct (`grep "payment_batches::list("` ne rend que le handler).
- **Le client est prêt.** `listPaymentBatches` accepte `limit` et `offset` (`frontend/src/lib/features/payment-batches/payment-batches.api.ts:17-28`, `payment-batches.types.ts:86-95`), et le type `ListResponse` porte `total`. Rien à ajouter.
- **Le motif de la charte.** `_bmad-output/planning-artifacts/charte-interface.md` TA4 (l. 107) : « Pagination commune, **cinquante lignes par page partout**, sans réglage de l'utilisateur ; compteur « 1–50 sur 120 », masqué s'il n'y a qu'une page » ; Q8 (l. 249). Le composant est `Pagination` (`frontend/src/lib/components/ui/pagination/pagination.svelte` : props `total`, `offset`, `limit`, `count` déjà traduit, `onoffset`, `data-testid` qui donne `-count`, `-prev`, `-next` ; une seule page : le compteur seul).
- **L'emploi de référence** : la liste des factures fournisseurs (`frontend/src/routes/(app)/supplier-invoices/+page.svelte`) : `?offset=` de l'adresse comme **source de vérité** lue par `page.url` (l. 81), `DEFAULT_LIMIT = 50` (l. 63), `navigate()` qui pose ou retire un paramètre (l. 139-158), jeton `requestSeq` contre les réponses qui se croisent (l. 169-176), **page au-delà du total : retour à la dernière page sans entrée d'historique** (l. 194-201), `$effect` qui relit à chaque changement d'adresse (l. 214-216), `<Pagination … onoffset={(o) => navigate({ offset: String(o) })} data-testid="supplier-invoices" />` (l. 363-372) avec les clés `supplier-invoices-count-one/-other` (`crates/kesh-i18n/locales/fr-CH/messages.ftl:3469-3470` et les trois autres locales). La story **reprend ce motif ; elle ne l'invente pas**. Les listes des contacts, des factures, des écritures, des utilisateurs, du journal d'audit et des produits l'emploient aussi.
- **La page des lots ne lit pas l'adresse aujourd'hui** : ni `page` de `$app/state`, ni `?offset=`. Elle charge dans `onMount` (l. 79-100, `reload()` avec les factures ouvertes et les comptes), sans jeton de lecture. `reload()` a deux autres appelants : la fin d'un envoi dont l'issue est inconnue (`void reload().catch(() => {})`, l. 147) et le succès d'une création (`await reload()`, l. 157).
- **Tests existants** : `frontend/src/routes/(app)/payment-batches/payment-batches-page.test.ts` (mocks de `listPaymentBatches`, réponses `{ items: [], total: 0 }`, l. 42, 86, 184, 248, 309 : **sans `offset` ni `limit`** ; l. 343-348 compte les appels de lecture ; ne vérifient aucun argument de `listPaymentBatches`) ; `payment-batches-dates-page.test.ts`. E2E : `frontend/tests/e2e/payment-batches.spec.ts` (`payment-batch-row` compté avant et après, l. 248-262 : **un lot de plus** après la réponse perdue ; `page.goto("/payment-batches")` l. 248, 466, 533).

## Recoupements (lus à la tête de chaque branche, `git diff origin/main...origin/<branche> -- 'frontend/src/routes/(app)/payment-batches/' frontend/src/lib/features/payment-batches/ frontend/tests/e2e/payment-batches.spec.ts`)

- **Epic 101 (avec 99 et 100)**, cinq fichiers : `payment-batches/+page.svelte` (+28/−5), `payment-batches-page.test.ts` (+100), `payment-batch-helpers.ts` (+20) et son test, `frontend/tests/e2e/payment-batches.spec.ts` (+56). **Ce qui recoupe la 106-4** : (a) `+page.svelte` : l'Epic 101 remplace `goto` par `openFromRow` (import `$lib/shared/navigation/open-from-row`), ajoute une colonne « Actions » (`<th>` + `IconLink` `payment-batch-open`, import `Eye`/`IconLink`) et remplace le filtre des comptes par `canDebitPaymentBatch` (101-1, #1843) ; **elle ne touche ni `reload()`, ni `limit: 100`, ni la liste en pagination** : le défaut y est **intact**. (b) La 106-4 ajoute un import (`Pagination`, `page`) et remplace le bloc de la liste entre `</table>` et `{/if}` : les hunks de l'Epic 101 sont dans l'`import` (haut), l'`onclick` de la ligne et l'`<th>` : **conflit de texte probable sur le bloc d'imports** (deux côtés ajoutent des imports : garder les deux) et sur `goto` (la 106-4 garde `goto` s'il sert encore ailleurs ; sinon l'Epic 101 le retire : garder son import). (c) `payment-batches-page.test.ts` : les +100 lignes de l'Epic 101 sont des blocs `describe` neufs, non ceux de la liste : ajout à ajout, sans conflit attendu.
- **Epic 105** : `git diff origin/main...origin/epic/105-deploiement-motifs-101` sur ces fichiers rend **le même diff que l'Epic 101** (105 part de 101 et n'a pas encore codé la 105-4). La fiche d'epic (§ Recoupements) dit : la **105-4 (#2130)** change `payment-batches/+page.svelte:103-104` (erreur de chargement : `catch` de l'`onMount`, rendu `errorMsg` l. 329-330, avis d'erreur avec geste pour réessayer, « aucun lot » seulement si la lecture a réussi). **Recoupement réel avec la 106-4**, dans `reload()`, l'`onMount` et le bloc `{#if loading}…{:else if errorMsg}…{:else if batches.length === 0}` : **c'est le même bloc de rendu que la 106-4 ajoute `Pagination` sous**. Le second arrivé dans `main` résout : si la 106-4 entre la première, la 105-4 écrit son avis dans la structure paginée (et son geste « réessayer » relance la lecture **de la page courante**, pas de la première) ; si la 105-4 entre la première, la 106-4 place `Pagination` sous le tableau et garde la chaîne `{:else if}` de la 105-4. **Le point d'attention de la fusion** : le geste « réessayer » de la 105-4 et le `$effect` de la 106-4 lisent la même fonction de lecture ; ne pas laisser deux chemins de lecture.
- **Story 106-6 (#950, même epic)** : même page, mais autres lignes (le champ date du formulaire, l. ~164) : à la 106-6 de rebaser sur la 106-4 (ordre de l'epic : 106-4 d'abord).
- **PR #1997 (Beat)** : ne touche pas cette page (fichier d'epic, § Recoupements) ; elle touche le chapitre du manuel `factures-fournisseurs-et-paiements.tex` : conflit mécanique possible sur la tâche « Manuel » ci-dessous.
- **Epic 77 (manuels)** : même chapitre : rejouer le diff du chapitre avant d'écrire.

## Décisions de conception

- **D1 — Le motif des factures fournisseurs, tel quel** : `?offset=` dans l'adresse, 50 lignes par page, `Pagination` sous le tableau, `navigate()` ; **pas de `?limit=`** lu depuis l'adresse (la charte TA4 : « sans réglage de l'utilisateur » ; la liste des factures fournisseurs en lit un, la 106-4 ne copie pas cette entorse). `offset` illisible, négatif ou non entier : 0. *Motif : l'adresse porte la page, le retour arrière et le signet marchent.*
- **D2 — Un seul chemin de lecture.** La lecture de la liste devient une fonction `load(off)` avec jeton `requestSeq` (comme `supplier-invoices/+page.svelte:169-176`), appelée **par un `$effect` sur l'adresse** et par les deux appelants actuels de `reload()` (réponse perdue, succès d'une création) : ils relisent **la page courante** ; **un lot créé avec succès ramène à la première page** (`navigate({ offset: null })`), où le nouveau lot, le plus récent, se trouve. Les factures ouvertes et les comptes bancaires (`loadOpenInvoices`, `listBankAccounts`) **ne se relisent pas** à chaque changement de page : ils restent lus au montage.
- **D3 — Page au-delà du total** (dernier lot sans suite, signet ancien) : retour à la dernière page, `replaceState`, comme `supplier-invoices/+page.svelte:194-201`.
- **D4 — Le serveur ne change pas** (voir prémisses). Le test manquant du dépôt s'ajoute (tâche 1) ; aucun nouveau paramètre, aucun tri choisi par l'utilisateur (le tri des colonnes est le travail de l'Epic 101/`SortHead`, hors de cette story : la page des lots n'en a pas, l'Epic 101 n'y en a pas ajouté).
- **D5 — Le compteur** : « N lot(s) » : nouvelles clés `payment-batches-count-one` / `-other` dans les **quatre** catalogues (le pluriel se choisit dans la page, comme `supplier-invoices-count-*`).
- **Cas rare écrit, non codé** : un lot créé ou annulé dans une autre fenêtre entre deux pages décale les offsets (une ligne vue deux fois ou sautée) ; la page suivante se relit à la demande. Aucun compte n'est faux, aucune donnée altérée (le lot n'est jamais perdu : il est dans la liste après relecture). Écrit au manuel en une phrase (tâche 6).

## Critères d'acceptation (chacun avec son test rouge, puis vert)

- **AC1 — Au-delà de cent, rien ne disparaît.** Avec 120 lots, la page 1 en montre 50 (lots 120 à 71), `listPaymentBatches` est appelé avec `{ limit: 50, offset: 0 }` (et non `limit: 100`) ; le compteur dit « 120 lots », la plage « 1–50 sur 120 » ; *Suivant* mène à `?offset=50` : les lots 70 à 21 ; encore *Suivant* : `?offset=100`, les lots 20 à 1 (20 lignes) ; *Suivant* y est éteint (`disabled`). Aucun lot n'est lu deux fois, aucun n'est omis (union des trois pages = 120 identifiants).
- **AC2 — Une seule page : pas de boutons.** Avec 30 lots : 30 lignes, le compteur « 30 lots », ni plage ni *Précédent*/*Suivant* ; avec 1 lot : « 1 lot » (singulier). Avec 0 lot : le message « Aucun lot de paiement » existant, **sans** `Pagination`.
- **AC3 — L'adresse porte la page.** Un signet `/payment-batches?offset=50` montre directement la deuxième page ; *Précédent* revient à l'adresse sans paramètre (`offset` 0 ne s'écrit pas) ; le retour arrière du navigateur relit la page précédente. `?offset=abc`, `?offset=-5` : première page. **`?limit=` dans l'adresse est ignoré** : la requête part avec `limit: 50`.
- **AC4 — Page au-delà du total.** `?offset=500` avec 120 lots : la liste s'affiche à `offset=100` (dernière page), sans entrée d'historique supplémentaire (`replaceState`).
- **AC5 — Les relectures gardent la page.** Une réponse perdue (issue inconnue) relit **la page courante** (même `offset`) ; un lot créé avec succès ramène à la première page et la relit (le nouveau lot, le plus récent, en tête).
- **AC6 — Les réponses qui se croisent.** Deux changements de page rapprochés : seule la réponse de la lecture la plus récente s'affiche (jeton), jamais celle d'une page périmée au-dessus du compteur de l'autre.
- **AC7 — Le dépôt tient ses bornes (test serveur, sans changement de code).** `payment_batches::list(pool, company, limit, offset)` sur 7 lots : `limit 3, offset 0` → les 3 plus récents (`created_at DESC, id DESC`), `total 7` ; `offset 3` → les 3 suivants, sans doublon ; `offset 6` → 1 lot ; `offset 9` → liste vide, `total 7` ; le total ne compte **que** la société demandée (un lot d'une autre société n'y entre pas). À `created_at` égal, l'`id` départage (ordre stable entre deux lectures).
- **AC8 — Le manuel dit la règle** (tâche 6) et le test `frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts` reste vert (la spec E2E cible des `data-testid`).

## Tâches (tests d'abord)

1. **Test rouge du dépôt (AC7)** : `crates/kesh-db/tests/payment_batches_repository.rs`, nouveau `#[sqlx::test(migrations = "./test-schema")]` (le fichier monte déjà `setup`, `make_invoice`, `new_batch` : l. 61, 147, 184), 7 lots dont un à `created_at` identique ; une seconde société seedée (`seed_accounting_company`). Le test **passe d'emblée** (le serveur est bon) : c'est un test de **fixation** ; sa valeur est qu'il casserait sous les mutations M5 et M6.
2. **Tests rouges de la page (AC1-AC6)** dans un nouveau fichier `frontend/src/routes/(app)/payment-batches/payment-batches-pagination.test.ts` (même mocks que `payment-batches-page.test.ts`, plus `page` de `$app/state` réactive comme dans `supplier-invoices-list-page.test.ts`) : des `PaymentBatchListItemResponse` fabriqués (identifiants seuls, aucun IBAN ni montant réel). Contrôler les **arguments** de `listPaymentBatches` (`{ limit: 50, offset }`), non seulement le rendu.
3. **Code de la page** : `payment-batches/+page.svelte` : imports `page` (`$app/state`) et `Pagination` ; `offset` dérivé de l'adresse (D1), `total` en `$state`, `load(off)` avec `requestSeq` (D2), `navigate()`, `$effect` de relecture, repli de la page au-delà du total (D3), `<Pagination … data-testid="payment-batches" />` sous le tableau ; les deux appelants de `reload()` branchés sur la lecture unique ; création réussie → `navigate({ offset: null })`. **Retirer le `limit: 100` en dur** et la constante : `PAGE_SIZE = 50`.
4. **i18n** : `payment-batches-count-one` / `-other` dans fr-CH, de-CH, en-CH, it-CH (`crates/kesh-i18n/locales/*/messages.ftl`, près de `payment-batches-empty`) ; recompter `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (1498 : valeur à recompter depuis la source après les ajouts, jamais à la main).
5. **E2E** : un test dans `frontend/tests/e2e/payment-batches.spec.ts` : créer 51 lots par l'API de démonstration (jamais sur la base du NAS ; sur une base jetable), ouvrir `/payment-batches`, `getByTestId("payment-batch-row")` compte 50, `payment-batches-next` mène à 1 ligne, `payment-batches-count` dit « 51 lots », *Précédent* revient. **Cibles par `data-testid` seulement.** Contrôle des tests existants : l. 248-262 comptent `avant` puis `avant + 1` : valable tant que la base d'E2E compte moins de 50 lots (à vérifier à la passe E2E ; sinon la page courante reste à 50 et le test échoue **sans défaut produit** : le corriger en ouvrant le lot par `lastResult`). 
6. **Manuel** (tâche ci-dessous).
7. **Recette visuelle** : captures (thème clair, base de démonstration, hors dépôt dans `kesh-gate-logs/e106/`) : première page avec plage et boutons ; dernière page (*Suivant* éteint) ; une seule page (compteur seul) ; liste vide.
8. **Gates** : ciblé en cours de route (`npm run test:unit -- payment-batches`, `cargo nextest run -E 'binary(payment_batches_repository)'`) ; complet au push, E2E complet au dernier commit de code ; `npm run check`, `npm run lint-i18n-ownership`, `npm run build`.

## Mutations qui doivent faire rougir les tests

- **M1** : remettre `limit: 100` (ou 200) dans la lecture → AC1 (l'argument et les 120 lots sur trois pages) rougit.
- **M2** : ignorer `total` (compteur = `batches.length`) → AC1/AC2 (« 120 lots », plage) rougissent.
- **M3** : lire `?limit=` de l'adresse → AC3 rougit (`?limit=200` doit partir à 50).
- **M4** : retirer le jeton `requestSeq` → AC6 rougit (une page périmée s'affiche).
- **M5** (serveur) : retirer `, id DESC` du tri → AC7 rougit (ordre instable à `created_at` égal).
- **M6** (serveur) : retirer `AND`/`WHERE company_id` du `COUNT(*)` → AC7 rougit (total d'une autre société).
- **M7** : la création réussie ne ramène pas à `offset` 0 → AC5 rougit.
- **M8** : retirer le repli au-delà du total → AC4 rougit.

## Tâche « Manuel » (`docs/manual/fr/…`, `.tex` seulement ; PDF non commités ; DE/IT/EN viendront plus tard)

Consigne de Guy du 2026-12-15 : **une règle s'écrit une fois, ailleurs on renvoie.** Le manuel ne dit nulle part que les listes comptent cinquante lignes par page (`grep -in "cinquante lignes\|par page" docs/manual/fr/chapitres` ne rend aucune règle de pagination des listes) : **la règle générale de la pagination n'est pas à écrire ici** (elle relève d'un chapitre d'usage général, à poser une fois par la story qui la déploie partout, hors périmètre). À écrire, **une fois**, dans `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, § « Paiements par fichier pain.001 » (`\label{sec:paiements-fournisseurs}`), après le premier point de l'énumération :
1. **La liste des lots** (*Quotidien* → *Paiements fournisseurs*) montre **cinquante lots par page**, du plus récent au plus ancien ; en dessous : le nombre de lots, la plage affichée et les boutons *Précédent* et *Suivant* (masqués quand tous les lots tiennent sur une page). Aucun lot n'est omis, quel nombre de lots qu'on ait.
2. **L'adresse porte la page** (`?offset=`) : le retour arrière du navigateur revient à la page précédente.
3. **Après la création d'un lot, la liste revient à la première page**, où le nouveau lot se trouve.
4. **Cas rare** (une phrase) : si un lot est créé dans une autre fenêtre pendant qu'on parcourt les pages, une ligne peut se voir deux fois ou manquer jusqu'à la page suivante relue ; rechargez la page.
Pas de « depuis la version 0.27.0 » dans le corps du manuel (règle de CLAUDE.md) : l'historique va à l'annexe « Ce qui a changé » de la release. Le chapitre est partagé avec la PR #1997 et l'Epic 77 : rejouer `git diff` du chapitre avant d'écrire ; **PDF aplatis avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour chercher une autre mention de « cent lots » ou d'une limite de la liste (`grep` du jeton `\b100\b` et de « cent » dans les chapitres des paiements et la FAQ).

## Modules touchés

Deux : `frontend/src/routes/(app)/payment-batches` (page et tests) et `crates/kesh-i18n` (4 catalogues) ; plus un test de `kesh-db` (aucun code de production changé) et le manuel. **Au plus cinq modules : pas de splitting.** Sans migration ; contrat de l'API inchangé ; aucun handler migré vers la couche de services.

## Angles morts assumés et défauts voisins (hors périmètre, une issue par problème)

- Pas de tri par colonne ni de filtre (statut, date) sur la liste : décision de l'Epic 101 / charte, non de #906.
- Le geste « réessayer » et l'avis d'erreur de chargement : **105-4 (#2130)**, voir Recoupements.
- Le message « date refusée » du formulaire : **106-6 (#950)**.
- Le décalage d'une page quand un lot apparaît dans une autre fenêtre : cas rare écrit au manuel (D5), non codé.

## Notes de version

*Corrigé* : la liste des **paiements fournisseurs** montre désormais tous les lots, cinquante par page, avec une pagination (nombre de lots, plage, *Précédent* et *Suivant*) ; au-delà de cent lots, les plus anciens n'étaient plus affichés. Aucune migration ; aucun changement de l'API.

## Questions pour Guy

Aucune décision de produit à trancher : la charte (TA4, Q8) fixe cinquante lignes par page. **Une précision, recommandation incluse** : après la création d'un lot, faut-il revenir à la première page (recommandé : le nouveau lot s'y trouve, c'est ce qu'on attend) ou rester sur la page courante ? *Recommandation* : première page (D2).

## Change Log

- 2026-12-16 : fiche rédigée (Sonnet 5.5) ; statut `drafted`, la validation adversariale suit par un autre agent.
