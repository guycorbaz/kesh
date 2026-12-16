# Story 106-5 : Comptes analytiques — un conflit de version est relu et montré, le second clic ne reboucle plus (#1369)

Status: drafted

<!-- Fiche rédigée le 2026-12-16 (Opus 5.5) avec `bmad-create-story`, depuis `epic/106-corrections-bugs` (partie de `origin/main` à `9d8340f3d`). Epic : `planning-artifacts/epic-106-corrections-bugs.md`. Clé `sprint-status.yaml` : `106-5-comptes-analytiques-409-reboucle`. Toutes les lignes citées sont lues dans ce worktree. Aucun code écrit. Validation adversariale à suivre, par un autre agent. -->

## Story

En tant que comptable de Kesh, quand quelqu'un a modifié un compte analytique pendant que je le modifiais, je veux que l'écran relise ce qui est enregistré, me le montre, et ne renvoie rien tout seul, pour que mon second clic ne rende pas le même refus sans explication, ni n'écrase une modification concurrente que je n'ai pas vue.

- Issue : [#1369](https://github.com/guycorbaz/kesh/issues/1369) (**P3**, `bug`). **Aucune migration, aucun changement de l'API, aucune règle comptable.**
- Modules de production touchés : **deux** (`frontend/src/lib/features/projects` et sa route `settings/projects`, `kesh-i18n`) ; le manuel français ne compte pas. La règle de splitting (plus de cinq) n'est pas atteinte.

## Le constat, relu au code de la branche

- `frontend/src/routes/(app)/settings/projects/+page.svelte:117-118` (`submit`, mode `edit`) : `updateProject(mode.project.id, { ...base, version: mode.project.version })`. La version envoyée est celle du projet **posé à l'ouverture** (`openEdit`, l. 81-90 : `mode = { kind: 'edit', project: p }`) et **jamais plus** mise à jour.
- Le `catch` (l. 126-129) n'écrit que `formError = err.message` et **ne relit rien** : ni le projet, ni la liste. **Conséquence** : après un `409 OPTIMISTIC_LOCK_CONFLICT` (`kesh-db/src/repositories/projects.rs:203-205`, `:227-229` ; code rendu par `kesh-api/src/errors.rs:5536-5542`), le second clic renvoie **la même version périmée** et rend le même 409 à chaque fois : une **boucle sans issue**, sans jamais montrer ce qui a changé. Le seul moyen d'en sortir est de fermer le panneau et de le rouvrir (`openEdit` relit `p` dans la liste, qui n'a pas été relue non plus : il faut recharger la page). C'est le défaut de la fiche 73-1a (#984) pour les comptes bancaires, **tel que la 73-1a l'a établi** : l'issue #984 décrivait un écrasement, le défaut réel était la boucle.
- L'**archivage** et le **désarchivage** (`toggleArchive`, l. 135-153) relisent déjà après toute erreur (`await load()`, l. 151, avec son commentaire l. 149-150) : **cette partie n'est pas défaillante** ; un test la fixe (AC8), sans la modifier.
- Les autres refus de la modification gardent leur message, sans relecture : un `409 RESOURCE_CONFLICT` (doublon de code), un `400 VALIDATION_ERROR` (hiérarchie, dates), une panne. Le déclencheur de la relecture est **le code `OPTIMISTIC_LOCK_CONFLICT`, jamais le statut 409** (comme `bank-accounts/+page.svelte:1122-1126`).
- La création (`createProject`) n'envoie pas de version : hors périmètre.
- Une modification ne se refuse pas sur un compte archivé (`update_for_company` ne lit pas `archived`, `kesh-db/src/repositories/projects.rs:192-232`) : un projet archivé entre-temps garde donc un formulaire valide, et la relecture doit le trouver **même quand « Afficher les comptes analytiques archivés » est décoché** (voir D2).

## Le motif existant (#984), que la story reprend

Trouvé par `gh issue view 984 --comments` (issue #984, fermée ou non : c'est son motif qui compte) et `git log --all --grep '#984'` : la **story 73-1a** (commits `404ee542b` tests rouges, `3df588568` code, `7d88e1c9c` tests ; fusionnée `83a56b489`, publiée v0.23.1, `35f683ce2`) ; fiche `_bmad-output/implementation-artifacts/73-1a-reponses-perdues-ecrans.md`. Briques **à importer telles quelles, non à réécrire** :

| Brique | Où | Emploi ici |
|---|---|---|
| `companyEditConflict(base, stored, input, fields, normalizers)` : comparateur à trois voies, générique en `K extends string` | `frontend/src/lib/features/settings/company-conflict.ts:102-137` | juge champ par champ : `merged` (champ non touché, repris), `changed` (touché des deux côtés), `already-saved`, `unchanged` |
| `conflictNotice(conflict, stored)` et `CompanyConflictNoticeState` | `company-conflict.ts:203-218` | l'état de l'avis |
| `CompanyConflictNotice.svelte` **avec** `field` | `features/settings/CompanyConflictNotice.svelte` | la ligne « Enregistré entre-temps » / « Repris de l'enregistrement entre-temps » **sous un champ** ; ses clés (`settings-company-conflict-changed`, `-merged`) sont génériques. Son avis **de bloc** (sans `field`) dit « la société » : **non employé**, comme pour le compte bancaire |
| Adaptateur des valeurs en chaînes canoniques | `features/bank-accounts/bank-account-conflict.ts:1-109` (`bankAccountConflictValues`, liste de champs `as const`, normaliseurs) | **modèle** du nouveau `project-conflict.ts` (D3) |
| Branchement dans la page | `bank-accounts/+page.svelte:1122-1131` (déclencheur par code), `:1143-1185` (`resolveEditConflict` : relit, juge, ferme sur `already-saved`, adopte la copie `base`, la version et les champs repris), `:1400-1403` (`conflictLine`), `:2017-2042` (avis de bloc et échec de relecture, région vive) | **modèle** du branchement ; l'avis de bloc, avec les mots du « compte analytique », est écrit en ligne, avec ses propres clés |

## Décisions

- **D1 — Déclencheur : le code `OPTIMISTIC_LOCK_CONFLICT`**, jamais le statut. Aucun autre refus ne déclenche de relecture.
- **D2 — La relecture lit le projet par son identifiant** : `GET /api/v1/projects/{id}` existe (`kesh-api/src/lib.rs:1531`, tout rôle, `kesh-api/src/routes/projects.rs:203-212`) mais **n'a pas de fonction cliente** (`projects.api.ts:20-23` ne liste que `listProjects`). La story ajoute `getProject(id)` au module d'API. *Motif* : relire la **liste** (`load()`) ne retrouve pas un projet archivé entre-temps quand le filtre « archivés » est décoché (`listProjects(includeArchived)`, l. 54), alors que la modification reste permise : la relecture par identifiant est indépendante du filtre. La liste est relue aussi, **sans** remplacer l'écran par « Chargement… » (voir tâche 4), pour que le tableau montre les valeurs enregistrées.
- **D3 — Les champs comparés** : `code`, `name`, `description`, `parentId`, `startDate`, `endDate`, dans l'ordre de l'écran (`+page.svelte:35-41` pour les `f*`). Forme canonique en chaîne, pour `base`, `stored` et `input` à l'identique : texte rogné, `null` → `''`, `parentId` en décimal. Normalisation comme le serveur : `trim()` du code et du nom (`validate_fields`, `kesh-api/src/routes/projects.rs:273`), description rognée, vide ⇔ `null` (`kesh-api/src/routes/projects.rs:289-292`). **Le code se compare tel quel** (sensible à la casse côté écran ; l'unicité sans casse est le travail du serveur, `RESOURCE_CONFLICT`).
- **D4 — Aucun renvoi automatique.** Après le 409, l'écran relit, juge, adopte la copie `base` et la version relues, reprend les champs non touchés, montre les valeurs, et **attend un clic**. Le clic suivant part avec la version relue.
- **D5 — `already-saved`** : le panneau se ferme sur un toast « Ces valeurs étaient déjà enregistrées. » (la réponse du premier clic s'est perdue, ou la même correction a été faite ailleurs).
- **D6 — Relecture impossible** (réseau, 5xx, 404) : un avis « Conflit de version et relecture impossible — rechargez la page. », la saisie reste ; aucun renvoi. Un second clic sur Enregistrer repart de zéro : il rend le même 409 et retente la relecture (pas de boucle muette : l'avis reste).
- **D7 — Ce qui n'est pas un champ.** Si c'est l'**archivage** (ou le désarchivage) qui a fait monter la version, aucun champ ne bouge : l'avis dit seulement que le compte a été relu, et le clic suivant passe. C'est correct (rien n'est écrasé) et suffit ; l'état archivé du projet relu est mis à jour dans la liste.
- **D8 — Cas rares, écrits au manuel, non codés** (consigne de Guy du 2026-12-04) : (a) un **parent** relu qui est devenu archivé n'est plus dans la liste des parents proposés (l. 216-221) : la valeur relue ne s'affiche pas comme option, et un nouvel enregistrement est refusé par le serveur avec son message ; (b) une relecture concurrente d'un autre onglet pendant l'envoi. Aucun ne fausse les comptes ni les données.

## Critères d'acceptation

1. **AC1 — La boucle est coupée.** Un `PUT` qui rend `409 OPTIMISTIC_LOCK_CONFLICT` déclenche une relecture du projet (`getProject(id)`) ; **aucun `PUT` ne part tant que l'utilisateur n'a pas recliqué**. Le clic suivant envoie la `version` relue (et non celle de l'ouverture).
2. **AC2 — Champ modifié des deux côtés** (`changed`) : sous le champ, « Enregistré entre-temps : *valeur* » (« (vide) » si effacé) ; la saisie reste ; un avis dit qu'enregistrer de nouveau remplacera ces valeurs.
3. **AC3 — Champ non touché mais changé ailleurs** (`merged`) : il prend la valeur relue, signalée sous le champ par « Repris de l'enregistrement entre-temps : *valeur* » ; un avis le dit. Pour le parent, la valeur s'affiche « code — nom », jamais l'identifiant ; pour une date, comme l'écran l'affiche.
4. **AC4 — `already-saved`** : le panneau se ferme, toast « Ces valeurs étaient déjà enregistrées. », aucun renvoi. **Sans** champ modifié au départ, ce n'est jamais `already-saved` (règle du comparateur).
5. **AC5 — `unchanged`** (aucun champ nommé, par exemple un archivage concurrent) : avis « Conflit de version : le compte analytique a été relu, enregistrez de nouveau. », la version relue est adoptée, le clic suivant réussit.
6. **AC6 — Relecture impossible** : l'avis d'échec (région `role="alert"`), la saisie reste, rien n'est renvoyé.
7. **AC7 — Un projet archivé entre-temps est relu** même filtre « archivés » décoché (le test fait rendre la liste sans lui et `getProject` avec lui).
8. **AC8 — Les autres refus ne relisent pas** : `409 RESOURCE_CONFLICT` (doublon de code), `400`, 500, panne : `formError` seul, `getProject` **non appelé**. L'archivage et le désarchivage gardent leur comportement (toast, puis `load()`, l. 145-152).
9. **AC9 — Un second conflit se juge contre les valeurs relues** : après la première relecture, `base` et la version sont celles du projet relu (un champ repris ne passe pas pour « touché » ; un deuxième 409 se juge contre elles).
10. **AC10 — L'avis se vide au départ de chaque envoi** (un refus d'une autre nature ne garde pas un avis périmé) et à l'ouverture, à la fermeture et à la réouverture du panneau.
11. **AC11 — Aucune régression de la création** : `createProject` n'envoie pas de version et ne relit rien sur une erreur.
12. **AC12 — Textes en quatre locales** (fr-CH, de-CH, it-CH, en-CH), clés `projects-conflict-*` ; pas de `.replace()` sur une variable : les variables passent par le troisième argument d'`i18nMsg` (consigne du composant `CompanyConflictNotice`).
13. **AC13 — Manuel** : voir la tâche « Manuel ».

## Tests — un test rouge d'abord, puis les mutations

- **T1 (rouge sur `main`)** `frontend/src/routes/(app)/settings/projects/projects-page.test.ts` : *page* — ouvrir la modification d'un projet, `updateProject` rejette `409 OPTIMISTIC_LOCK_CONFLICT`, `getProject` rend une version plus haute ; **on s'attend** à ce qu'un second clic envoie la version relue (aujourd'hui : la même version périmée, `getProject` n'existe pas). Nouveau mock `getProject` dans le `vi.mock` de `projects.api` (l. 19-25), qui n'en a pas.
- **T2** : un test par AC2 à AC9 (valeurs affichées, avis, `already-saved`, `unchanged`, relecture en échec, projet archivé hors liste, autres refus, second conflit).
- **T3 (unitaire)** `frontend/src/lib/features/projects/project-conflict.test.ts` : canonisation (`null` → `''`, `parentId` décimal, rognage, description vide ⇔ `null`), ordre des champs, composition avec `companyEditConflict` (trois voies : `merged`, `changed`, `already-saved`).
- **T4 (unitaire)** `frontend/src/lib/features/projects/projects.api.test.ts` ou équivalent existant : `getProject(id)` appelle `GET /api/v1/projects/{id}`.
- **T5 (E2E, un seul parcours)** `frontend/tests/e2e/projects-conflict.spec.ts` (**fichier neuf**, pour ne pas recouper la spec que l'Epic 101 a étendue de 242 lignes) : conflit simulé par `page.route` sur le `PUT` (409 une fois), puis le second clic aboutit avec la version relue ; cibles par **`data-testid`** (`project-form`, `project-submit`, `project-conflict-notice`, `project-conflict-changed-name`), **jamais un libellé traduit** (garde `frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts`). Lancée avec `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8`, locale installée.
- **Compteurs** : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (valeur lue : `4326`, l. 1498 ; **se recompte depuis la source** après l'ajout des clés et après toute fusion) ; garde d'exhaustivité des quatre locales ; `npm run lint-i18n-ownership`.

### Mutations (chacune doit faire rougir un test nommé)

- **M1** : retirer l'appel de relecture (`getProject`) du `catch` → T1 rougit (second clic avec l'ancienne version).
- **M2** : déclencher sur tout `409` au lieu du code `OPTIMISTIC_LOCK_CONFLICT` → AC8 rougit (le doublon de code relirait).
- **M3** : ne pas adopter la version relue (garder `mode.project.version`) → AC1 / AC9 rougissent.
- **M4** : renvoyer automatiquement après la relecture → AC1 (« aucun `PUT` avant le clic ») rougit.
- **M5** : relire par la liste filtrée (`load()` seul) au lieu de `getProject` → AC7 rougit.
- **M6** : `already-saved` sans champ modifié au départ (supprimer la condition `modifiedBefore`, dans une copie locale du comparateur) → test T3 rougit.
- **M7** : afficher le `parentId` brut au lieu de « code — nom » → AC3 rougit.
- **M8** : ne pas vider l'avis au départ de l'envoi → AC10 rougit.

*Après toute mutation restaurée par `cp`/`mv`, toucher le fichier (cargo/vite garde le binaire muté).*

## Tâches et modules

1. **Tests d'abord** : T1, T3, T4 rouges (commit « tests rouges »), puis T2.
2. `features/projects/projects.api.ts` : ajouter `getProject(id): Promise<ProjectResponse>` (`apiClient.get`, l. 20-23 comme voisin) ; JSDoc.
3. `features/projects/project-conflict.ts` (**nouveau**) : liste des champs `as const`, `ProjectEditSource`, `projectConflictValues(...)`, `projectEditSourceOf(p)`, normaliseurs si besoin ; **modèle** : `bank-account-conflict.ts`. DRY : **n'écrit pas** de second comparateur, importe `companyEditConflict`.
4. `routes/(app)/settings/projects/+page.svelte` : `formBase` (copie canonique prise à `openEdit`, l. 81-90), `editConflict` (`{ notice, reloadFailed } | null`), vidés à `resetForm` (l. 66-74), à l'ouverture et à `cancel` (l. 92-95) ; dans `submit` (l. 97-133), **avant** l'écriture de `formError` dans le `catch`, la branche `err.code === 'OPTIMISTIC_LOCK_CONFLICT'` → `resolveEditConflict(id)` (relit par `getProject`, relit la liste sans bascule « Chargement… » : option de `load()` ou fonction voisine, juge, adopte `formBase`, la version et les champs repris) ; remplacer `mode.project` par le projet relu pour que la version suivante soit la bonne ; avis de bloc (région `role="status" aria-live="polite"`, vide dès l'ouverture) et lignes `CompanyConflictNotice` sous les champs (`data-testid` dérivés de `testid="project-conflict"`).
5. `kesh-i18n` : clés `projects-conflict-will-replace`, `-merged`, `-already-saved`, `-reload-failed`, `-reloaded` dans les quatre `messages.ftl`, **avec les mots du compte analytique** (la clé `settings-company-conflict-*` parle de la société, `bank-accounts-conflict-*` du compte bancaire). Le dev vérifie à `lint-i18n-ownership` si la clé `already-saved` peut se partager ; sinon une clé propre.
6. **Recette visuelle** (consigne du CLAUDE.md, contrôle visible) : captures, **thème clair seulement**, sur une base de démonstration, dans `/home/gcorbaz/devel/kesh-gate-logs/e106/` : avis `changed`, avis `merged`, `unchanged`, échec de relecture, panneau après `already-saved`.
7. **Manuel** (voir ci-dessous).
8. Gates : voir *Ressources*.

## Manuel (`docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`, `.tex` seulement)

*Une règle s'écrit une fois ; ailleurs on renvoie (consigne de Guy du 2026-12-15).* La règle générale est **déjà écrite** : `facturation.tex:423` (`\label{sec:conflit-societe}`) pour la société, et `comptes-bancaires.tex:203-210` (`\label{sec:conflit-compte-bancaire}`) pour le compte bancaire. **On n'en recopie pas le texte** : une courte sous-section renvoie à `\S\ref{sec:conflit-societe}` et dit seulement ce qui est propre au compte analytique. À écrire :

- Une sous-section de `\section{Comptabilité analytique}` (après « Corriger un compte », ligne 25, ou en règle de la liste `\keshregles`, l. 28-34) : « Si le compte a changé entre-temps ». Elle dit : la règle de `\S\ref{sec:conflit-societe}` vaut aussi pour **la modification d'un compte analytique** ; quels champs sont comparés (code, nom, description, compte parent, début, fin) ; que Kesh **relit le compte avant de vous laisser recommencer** et ne renvoie rien seul ; que le parent s'y lit par son code et son nom ; que le compte relu s'obtient même s'il a été **archivé entre-temps**, filtre des archivés décoché.
- Ce qui ne relit pas : un doublon de code, une date refusée, une panne gardent le message du serveur ; **l'archivage et le désarchivage relisent la liste** après toute erreur (déjà vrai, jamais écrit : à vérifier au manuel et à ajouter s'il manque).
- **Cas rares, une phrase** (D8) : si le parent relu a été archivé entre-temps, il n'est plus proposé et l'enregistrement est refusé avec le message du serveur.
- Si la phrase de `comptes-bancaires.tex:203-210` ou de `facturation.tex:423` dit « la règle écrite pour la société », rien à y changer.
- **PDF aplati avant de greper** : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` (consigne du prompt de passe) ; les PDF ne se commitent pas (`epic/…`), seul le `.tex` change.

## Recoupement avec l'Epic 101 (lu : `git diff origin/main...origin/epic/101-corrections-0270 -- 'frontend/src/routes/(app)/settings/projects/'`)

L'Epic 106 part de `main` ; l'Epic 101 (avec les Epics 99 et 100) a remanié la page : `+page.svelte` (+329 lignes, `settings/projects/`), `projects-page.test.ts` (+706), `features/projects/project-form.ts` (nouveau, 87 lignes) et `project-form.test.ts` (+192), `frontend/tests/e2e/projects.spec.ts` (+242), `project-reassignment.spec.ts` et `ProjectReassignDialog.test.ts` (quelques lignes). **Le second arrivé dans `main` résout**, en gardant les deux intentions. Ce qui recoupe, précisément :

1. **`submit()` et son `catch`** : l'Epic 101 réécrit la validation (`validateProjectForm`, `focusFirstInvalid`) et le `catch` (`classerRefusServeur` → `errors`/`erreursServeur` par champ, sinon `formError`, puis `focusFirstInvalid`). Le **409 de version** y tombe dans `{ formulaire: true }` (`project-form.ts`, doc-comment de `classerRefusServeur` : « 409 de version … message de formulaire ») et **la boucle y subsiste** : l'Epic 101 ne corrige pas #1369. **Résolution** : la branche `OPTIMISTIC_LOCK_CONFLICT` s'écrit **avant** `classerRefusServeur`, et `classerRefusServeur` reste intact (la fiche n'y touche pas).
2. **`openEdit`/`resetForm`/`cancel`** : l'Epic 101 y ajoute `resetForm()`, `ouverture++`, `startInvalide`/`endInvalide`, la gestion du focus et le garde `if (submitting) return`. `formBase` et `editConflict` se remettent dans le `resetForm` **de l'Epic 101**, pas dans une copie de celui de `main`.
3. **Les champs** : l'Epic 101 remplace `<input type="date">`, `<select>` et `<label>` par `DateInput`, `NativeSelect` et `FormField` (erreurs sous le champ). Les lignes `CompanyConflictNotice` se posent **sous chaque `FormField`**, hors du `FormField` (son `error` est réservé aux refus du serveur). **Point à contrôler à l'intégration** : une **date reprise** (`merged`) doit s'afficher dans `DateInput`, qui se recrée par `ouverture` (« C-6 ») : adopter `fStartDate`/`fEndDate` demande de relever `ouverture` (ou équivalent), sinon la valeur adoptée ne s'affiche pas. À écrire dans le test d'intégration des dates reprises.
4. **Le mock `projects.api`** de `projects-page.test.ts` (l. 19-25 sur `main`) : l'Epic 101 le remanie ; les deux branches ajoutent des tests au même fichier (la nôtre : `getProject` au mock). Résolution : garder les deux ensembles de tests ; recompter les compteurs.
5. **Valeur des dates affichée dans l'avis** : sur `main`, une date est ISO (`<input type="date">`) ; l'Epic 101 la lit au format de l'utilisateur. L'avis d'un conflit de date doit utiliser **le même formateur que `DateInput`** après l'intégration : à vérifier au second arrivé.
6. **E2E** : l'Epic 101 étend `projects.spec.ts` ; **cette fiche n'y touche pas** (spec neuve `projects-conflict.spec.ts`, T5).
7. **Compteurs** : `sitesTotal` (i18n-keys.test.ts) et les quatre `messages.ftl` : un bloc chacun, conflit à résoudre en gardant les deux côtés, recomptés depuis la source.
8. **Dans l'Epic 106** : la **106-6** (#950, date refusée, message lisible) touche la **même page** et vient **après** celle-ci (ordre de l'epic : 106-4, 106-5, 106-6, 106-7) ; `classerRefusServeur` (Epic 101) mentionne déjà « 422 en texte (`UNKNOWN_ERROR`, #950) ».

Pas de recoupement avec l'Epic 105, ni avec la PR #1997 (aucun fichier de `settings/projects/`, d'après le fichier d'epic).

## Ressources et gates

- Port de test, bases `kesh_<clé>` et journaux dans `/home/gcorbaz/devel/kesh-gate-logs/e106/` : à réserver par l'orchestrateur au lancement (aucun conteneur redémarré ni recréé par l'agent, `docs/agents-orchestration.md`). Verrou `flock …/.gate.lock` et `scripts/mem-guard.sh` pour tout travail lourd.
- **Gate ciblé entre les passes** : `npm run check`, `npm run lint-i18n-ownership`, `vitest` des fichiers touchés, `cargo fmt --all -- --check`. **Gate complet** avant tout push et à la clôture : `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet (seuls échecs attendus, `docs/testing.md`). Le story file n'affirme que ce qui a tourné.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Pas de ⚠️ : aucune rupture de contrat.* **v0.27.0 si l'epic est prêt avant la coupure, sinon la suivante (numéros provisoires).** « Comptes analytiques : quand un compte a été modifié par quelqu'un d'autre pendant que vous le modifiez, Kesh relit le compte, montre ce qui a changé et attend votre clic au lieu de refuser sans explication à chaque essai (#1369). »

## Question ouverte

Aucune décision de produit n'est requise : la règle est celle de la 34-6 et de la 73-1a, déjà décidée. **Recommandation** (seule marge de la fiche) : écrire en ligne l'avis de bloc avec les mots du « compte analytique » (D5/AC5, tâche 5) plutôt que de généraliser `CompanyConflictNotice` (hors périmètre ; une généralisation toucherait la société et les comptes bancaires, deux modules de plus).

## Change Log

- 2026-12-16 — Fiche rédigée (`bmad-create-story`, Opus 5.5) : constat relu au code, motif #984 repris de la 73-1a, recoupement avec l'Epic 101 relu au diff. Statut `drafted` ; validation adversariale à suivre.
