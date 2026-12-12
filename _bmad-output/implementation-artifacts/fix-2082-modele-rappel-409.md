# Correctif : personnaliser un niveau de rappel n'est plus refusé (409) quand seul le Générique est personnalisé (#2082)

Status: drafted

*Fiche rédigée le 2026-12-13, branche `fix/2082-modele-rappel-409`, partie de `origin/main` à `f24f44945`. Issue #2082 (P2, `bug`), milestone v0.27.0. **Décision de Guy du 2026-12-13** : story de correction dans la v0.27.0 si elle tient avant le samedi 19 décembre à midi, sinon dans la v0.27.1. **Sans migration** (vérifié, § Prémisses 6). Aucun changement de contrat documenté : `c` (§ Prémisses 7). À valider (boucle de `bmad-create-story validate`) avant le développement.*

## Intention

En tant qu'**administrateur**, je veux **enregistrer un modèle de rappel propre à un niveau** (Rappel 1, 2, 3…) **même quand le modèle Générique de la langue est personnalisé**, afin de ne plus voir « Conflit de version — le modèle a été rechargé » alors que personne d'autre n'a rien modifié.

Aujourd'hui, dès que le Générique (niveau 0) d'une langue est personnalisé, le premier enregistrement d'un niveau qui n'a pas encore de modèle propre est refusé par un 409 `OPTIMISTIC_LOCK_CONFLICT`. Le second enregistrement passe (l'écran a rechargé le niveau entre-temps), mais il a écrasé le brouillon par le texte rechargé. Rien n'est faux dans les comptes ; le geste est impossible à faire du premier coup, et le message accuse un autre administrateur qui n'existe pas.

## Prémisses (lues au code, `origin/main` à `f24f44945`)

1. **La cause est côté serveur : la lecture annonce une version qui n'appartient pas au niveau lu.**
   - `get_effective` (`crates/kesh-db/src/repositories/email_templates.rs:106-130`) lit `level_number IN (N, 0) ORDER BY level_number DESC LIMIT 1` : pour un niveau N sans ligne propre, il trouve la **ligne du niveau 0** et la convertit par `to_effective_override(&r, level_number)` (l. 127).
   - `list_effective_for_company` (l. 139-189) fait la même cascade sur les lignes préchargées (l. 163-180 : niveau exact, sinon niveau 0) et appelle aussi `to_effective_override(r, level)` (l. 182).
   - `to_effective_override` (l. 67-78) recopie **toujours** `version: Some(row.version)` (l. 74), y compris quand `row.level_number` (0) diffère du niveau demandé. Son `level_number` est le niveau demandé (l. 71) : la réponse dit donc « niveau 1, version 1 » alors que le niveau 1 n'a aucune ligne.
   - La route rend ces champs tels quels (`crates/kesh-api/src/routes/email_templates.rs:46-58`, `version: t.version`, l. 54).
2. **L'écriture est juste ; c'est la promesse de la lecture qui est fausse.** `upsert_override` (`email_templates.rs:252-376`) donne à `expected_version` une sémantique double, documentée en tête du fichier (l. 8-11) : `None` = « aucune ligne propre n'existe » → `INSERT` (l. 265-313) ; `Some(v)` = « je modifie la ligne propre à la version v » → `SELECT … FOR UPDATE` sur **le niveau demandé** (l. 317-326), puis `OptimisticLockConflict` si la ligne n'existe pas (l. 328-332) ou si la version diffère (l. 334-337). Un `Some(v)` sur un niveau sans ligne est un conflit légitime (ligne disparue sous les pieds du client) : ce contrôle **reste** tel quel.
3. **Le client envoie fidèlement ce que le serveur lui a dit.** L'écran (`frontend/src/routes/(app)/settings/email-templates/+page.svelte`) charge la liste au montage et range chaque combinaison dans `templatesMap` (l. 115-122) ; `save()` envoie `expectedVersion: templatesMap[key]?.version ?? null` (l. 156). Avec la version du Générique en main, il envoie `Some(v)` pour un niveau sans ligne → 409 (l. 171-177), puis `reloadCurrent()` (l. 131-139) recharge le niveau et **remplace le brouillon** (`syncDraftFromTemplate`, l. 138). Le client n'a aucun moyen de savoir qu'un niveau est hérité : la réponse ne le dit pas (`isDefault: false` pour un niveau hérité d'un Générique personnalisé, comme pour une ligne propre). **Le défaut n'est donc pas côté client** ; le client n'a pas à deviner.
4. **La version périmée de M1 (revue P2 de la 77-19b) a la même cause.** Après *Restaurer le défaut* sur le Générique, `submitRestore` (l. 189-212) ne recharge que la combinaison active (`reloadCurrent`, l. 209) ; `selectLevel` ne recharge rien (l. 103-107). `templatesMap[N]` garde donc la version v du Générique supprimé, et le premier enregistrement du niveau N repart avec `expectedVersion = v` → 409 de nouveau (`kesh-gate-logs/e77/77-19b/review-P2.md`, M1). Si la lecture rend `version: null` pour un niveau hérité, `templatesMap[N].version` vaut `null` dès le chargement, **et le reste** après une restauration ou une modification du Générique : l'enregistrement passe par l'`INSERT`. Un seul correctif ferme les deux chemins, sans toucher à l'écran.
5. **Reproduction** (`kesh-gate-logs/e77/77-19b/repro-409.txt`, installation jetable) : `PUT …/invoice_reminder/FR?level=0` sans version → 200, `version: 1` ; `GET …?level=1` → `levelNumber: 1`, `version: 1`, `isDefault: false` ; `PUT …?level=1` avec `expectedVersion: 1` → **409** ; le même `PUT` sans `expectedVersion` → 200 (crée la ligne du niveau 1).
6. **Migration : aucune.** Le correctif change la conversion `EmailTemplate` → `EffectiveEmailTemplate` en mémoire ; ni table, ni colonne, ni donnée. `kesh_version_min_required` n'est pas touché. Contrôle à l'exécution : `git diff --stat origin/main -- crates/kesh-db/migrations crates/kesh-db/test-schema` vide.
7. **Contrat de l'API.** Les routes `…/admin/email-templates` sont réservées à l'administrateur, fermées aux clés API (`docs/api-external.md:82`, « modèles d'e-mail » parmi les opérations de l'interface web ; manuel `securite.tex:70`) ; aucun schéma OpenAPI ; `docs/api-external.md` ne décrit ni leur corps ni le champ `version`. Le seul client est l'écran. Rendre `version: null` pour un niveau hérité n'enfreint aucun contrat documenté : **`c`**, sans ⚠️. (La v0.27.0 est de toute façon `b`, par sa migration de la 102-5.) Les commentaires qui décrivent le champ disent « `null` quand `isDefault = true` » : ils se corrigent (§ Grep du symptôme).
8. **Les envois ne lisent pas `version`.** `get_effective` sert aussi à l'envoi d'une facture (`invoice_email.rs:300`), au rappel (`invoice_email.rs:427`) et à l'e-mail d'essai (`email_test.rs:213`) : ils ne lisent que `subject` et `body`. Le texte envoyé ne change pas.

## Conception — la correction la plus simple

**Une ligne de serveur** : `to_effective_override` ne rend la version que si la ligne lue est **propre au niveau demandé**.

```rust
version: (row.level_number == requested_level).then_some(row.version),
```

- `is_default` reste `false` pour un niveau hérité d'un Générique personnalisé : le texte servi est bien un texte personnalisé (badge *Personnalisé* inchangé, aucun contrôle visible ne change).
- La sémantique de `expectedVersion` devient vraie de bout en bout : `version: null` ⇔ « ce niveau n'a pas de ligne propre » ⇔ l'enregistrement crée la ligne.
- **Écran inchangé.** Pas de rechargement automatique de la liste, pas de champ neuf, pas de nouvelle tentative silencieuse après un 409 : la règle du dépôt préfère un refus ou un geste explicite à un automatisme, et ici il n'y a plus rien à refuser.
- **Écrit, non codé** : un client qui envoie encore la version du Générique pour un niveau hérité reçoit toujours un 409 (Prémisse 2) ; c'est le verrou optimiste correct pour un client qui croit à une ligne absente.

**Options écartées.**
- Champ neuf `isInherited` (proposé dans l'issue) : ajout au contrat, au type TypeScript et à l'écran, pour une information que `version: null` porte déjà. Plus lourd, sans gain pour ce défaut.
- Côté client seul (ne pas envoyer de version pour un niveau N > 0 dont le texte égale celui du Générique) : devinette fragile, fausse quand un niveau propre a le même texte que le Générique.
- Recharger toute la liste après chaque enregistrement ou restauration du Générique : automatisme, et il violerait l'invariant de l'écran sur les brouillons (`+page.svelte:5-7`).

## Critères d'acceptation (chacun avec son test rouge, puis vert)

- **AC1 — la lecture d'un niveau hérité ne rend pas de version** (dépôt). Générique `invoice_reminder` FR personnalisé (version 1), aucun niveau propre : `get_effective(…, 1)` rend `version == None`, `is_default == false`, le sujet du Générique, `level_number == 1` ; `list_effective_for_company(…, 3)` rend la même chose pour les niveaux 1, 2 et 3 en FR, et **`Some(1)` pour le niveau 0**. Une ligne propre au niveau 2 (créée ensuite) rend `Some(1)` au niveau 2 seulement. Test : `crates/kesh-db/tests/email_templates_repository.rs`, nouveau test à côté de `reminder_level_override_beats_generic_override` (l. 608). **Rouge aujourd'hui** : `Some(1)` au niveau 1.
- **AC2 — le scénario de l'issue passe du premier coup** (bout en bout, route). `PUT ?level=0` (sans version) → 200 ; `GET ?level=1` → `version` nul ; `PUT ?level=1` avec **`expectedVersion` égal à la valeur lue** (et non une constante écrite dans le test) → **200**, `version: 1`, `levelNumber: 1` ; `GET ?level=1` → le texte du niveau 1, `version: 1` ; `GET ?level=2` → toujours le Générique, `version` nul. Test : `crates/kesh-api/tests/email_templates_e2e.rs`, nouveau test près de `level_query_param_crud_and_validation` (l. 545). **Rouge aujourd'hui** : le `GET` rend 1, le `PUT` rend 409.
- **AC3 — la liste suit la même règle, et la restauration du Générique ne laisse pas de version périmée** (route, chemin M1). `PUT ?level=0` ; `GET /admin/email-templates` (liste) : l'entrée `invoice_reminder`/FR/niveau 1 a `version` nul ; `DELETE ?level=0` ; `PUT ?level=1` avec l'`expectedVersion` **lu dans la liste d'avant la restauration** → **200**. Test : même fichier. **Rouge aujourd'hui** : la liste rend 1, le `PUT` rend 409.
- **AC4 — le verrou optimiste reste entier** (non-régression, route). (a) Niveau 1 avec ligne propre en version 1 : `PUT ?level=1` avec `expectedVersion: 2` → 409. (a2) **Même niveau N (N = 1) qui a déjà sa ligne propre : `PUT ?level=1` sans `expectedVersion` → 409** : l'`INSERT` heurte l'unicité `(company_id, template_type, language, level_number)` et se rend en `OptimisticLockConflict` (`email_templates.rs:287-290`) ; la ligne garde son texte et sa version 1. C'est le 409 légitime de deux administrateurs qui créent le même niveau ; le test de dépôt `upsert_override_create_conflicts_when_row_already_exists` ne le couvre qu'au niveau 0. (b) Niveau hérité : `PUT ?level=1` avec `expectedVersion: 1` (la version du Générique, celle d'un écran ouvert avant le correctif) → **409**, et aucune ligne créée au niveau 1. (c) Générique : `GET ?level=0` rend `version: 1` ; `PUT ?level=0` avec cette version → 200, `version: 2`. Ce test est **vert avant et après** : il garde ce que le correctif ne doit pas changer, et sert de cible aux mutations (b) et (e).
- **AC5 — à l'écran** (Playwright, `frontend/tests/e2e/email-templates.spec.ts`). Type *Rappel de facture*, niveau *Générique*, FR : modifier l'objet, *Enregistrer* → « Modèle enregistré » ; niveau *Rappel 1* : le badge dit *Personnalisé* (texte du Générique) ; modifier l'objet, *Enregistrer* → « Modèle enregistré », **aucun** « Conflit de version », et le brouillon saisi est celui qui reste affiché ; recharger la page : *Rappel 1* porte le texte saisi, *Rappel 2* celui du Générique. Second cas, même spec : Générique personnalisé, *Restaurer le défaut* sur le Générique (modale), puis *Rappel 1* dont seul l'objet est remplacé par un texte propre au test, enregistré dans le **même onglet**, sans recharger → « Modèle enregistré ». Le test **asserte le texte réellement enregistré** : après rechargement de la page, *Rappel 1* porte exactement l'objet saisi et le corps qui était affiché au moment d'enregistrer, c'est-à-dire **l'ancien corps du Générique personnalisé**, resté à l'écran après la restauration (§ Angles morts) ; *Générique* porte le modèle fourni. Le test fixe ainsi le comportement écrit au manuel, sans le cacher. Les deux tests nettoient leurs modèles (restauration des niveaux touchés) pour ne pas polluer les autres. **Rouges aujourd'hui** : toast de conflit au premier enregistrement.
- **AC6 — les envois sont inchangés.** Les tests existants de cascade (`reminder_level_override_beats_generic_override`, `reminder_get_effective_falls_back_to_rust_default_level`) et ceux de l'envoi de rappel restent verts sans modification de leurs assertions de texte.

## Tâches (tests d'abord)

1. **Tests rouges** : AC1 (dépôt), AC2 et AC3 (route), AC5 (Playwright) ; AC4 écrit en même temps (vert). Commit « test rouge ».
2. **Correctif** : `to_effective_override` (`email_templates.rs:67-78`), une ligne ; doc `///` de la fonction : « la version n'est rendue que pour une ligne propre au niveau demandé ; un niveau hérité du Générique n'a rien à verrouiller ».
3. **Commentaires** (§ Grep du symptôme) : doc du champ `version` de `EffectiveEmailTemplate` (`crates/kesh-db/src/entities/email_template.rs:159`), du DTO (`crates/kesh-api/src/routes/email_templates.rs:40`), du type TypeScript (`frontend/src/lib/features/email-templates/email-templates.types.ts:5-7` et `:26`) : « `null` quand le niveau n'a pas de ligne propre (texte par défaut, ou hérité du Générique) ».
4. **Manuel** (§ Tâche « manuel »).
5. **Gates** : `cargo fmt --all -- --check` ; `clippy -D warnings` ; `cargo nextest run -E 'binary(email_templates_repository) | binary(email_templates_e2e)'` en cours de boucle ; **gate complet** avant push (la story touche un repository : exception `kesh-db`, gate complet aussi en cours de boucle dès qu'un patch touche `email_templates.rs`) ; frontend `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` (le type TypeScript ne change que par son commentaire) ; **E2E Playwright complet** au dernier commit de code, montage de `docs/testing.md`.

## Mutations à jouer

Chaque mutation doit faire rougir au moins un test ; toucher le fichier après restauration (cargo garde sinon le binaire muté).

- **(a)** Retour à `version: Some(row.version)` → AC1, AC2, AC3 rougissent.
- **(b)** Fausse cible : `(row.level_number != 0).then_some(…)` → le Générique propre perd sa version (niveau hérité et niveau propre restent justes) : AC1 (niveau 0 attendu `Some(1)`) et AC4 (c) rougissent.
- **(c)** Correctif appliqué à `get_effective` seulement (conversion dupliquée, `list_effective_for_company` laissé à `Some`) → AC1 (partie liste) et AC3 rougissent.
- **(d)** Correctif appliqué à la liste seulement → AC1 (partie `get_effective`) et AC2 rougissent.
- **(e)** Assouplissement côté écriture à la place du correctif de lecture : dans `upsert_override`, branche `Some(v)`, ligne absente → basculer sur l'`INSERT` au lieu du conflit → AC4 (b) rougit (une ligne serait créée avec une version fausse en main).
- **(f)** `is_default: true` pour un niveau hérité → AC1 (`is_default == false`) et AC5 (badge *Personnalisé*) rougissent.

## Tâche « manuel » (règle visible)

- **Le texte en cause n'est pas dans `main`.** La 77-19b (branche `origin/story/77-19b-email-rappels`, tête `caa0f108e` au 2026-12-13) réécrit le chapitre *Premier démarrage* du manuel d'administration et y pose, dans la liste des modèles de rappel, la phrase `% R1551` (`docs/manual/fr/chapitres/administration/premier-demarrage.tex:198` de cette branche) : « Tant que le modèle Générique est personnalisé, Kesh refuse un premier modèle propre à un niveau de rappel, avec le même message. Ce défaut est connu et sera corrigé. » La marche de contournement a été retirée sur décision de Guy (commit `caa0f108e`).
- **Ce correctif remplace cette phrase par la règle juste**, en gardant le marqueur `% R1551` (le décompte de 55 marqueurs de la 77-19b reste juste ; sa ligne d'inventaire, elle, change : § Recoupements) :
  > « Dans une langue, un niveau sans modèle propre affiche le modèle qui s'applique à lui dans cette langue. Enregistrer ce niveau crée son modèle propre dans cette langue, même sans changement du texte. Ce modèle ne suit plus les changements du Générique. Limite connue~: après une modification ou une restauration du Générique, l'écran peut garder l'ancien texte d'un niveau, et l'enregistrement le garderait. Rechargez la page avant de modifier un niveau de rappel. » `% R1551`
  - Consignes suivies (revue P3 de la 77-19b, `kesh-gate-logs/e77/77-19b/review-P3.md`) : la règle est **limitée à la langue** (la cascade filtre par langue, `email_templates.rs:115` et `:166-175`) ; **aucune promesse d'avenir** (ni « sera corrigé », ni « pour l'instant ») ; la partie qui décrit une limite prend la forme « Limite connue~: … ». Le reste est une règle d'usage, non une limite.
- **Retouche de R456** (manuel utilisateur, `docs/manual/fr/chapitres/utilisateur/facturation.tex`, item `% R456` à la l. 694, dans le bloc de règles qui commence l. 688 ; dans `main`). La règle dit que *Restaurer le défaut* « reprend le modèle par défaut, par niveau et par langue ». C'est une promesse fausse dans **deux cas**, quand le Générique de la langue est personnalisé ; elle se corrige ici, sans issue (règle du 2026-12-05) :
  1. **le niveau a un modèle propre** : la restauration le supprime (`email_templates.rs:409-413`), et le niveau prend alors le **Générique personnalisé** de la langue, non le modèle fourni (cascade, `email_templates.rs:101-105`, `:163-180`) ;
  2. **le niveau n'a pas de modèle propre** : le `DELETE` ne trouve aucune ligne (`email_templates.rs:403-407`) ; la restauration n'a rien à faire (l'écran annonce pourtant « Modèle par défaut restauré » : c'est l'issue voisine).
  - Texte proposé, même marqueur, phrases courtes :
  > « Un modèle déjà enregistré garde son texte. \emph{Restaurer le défaut} supprime votre texte, sans retour, pour ce niveau et cette langue. Le niveau reprend alors le modèle qui s'applique à lui~: le Générique de la langue s'il est personnalisé, sinon le modèle fourni. Un niveau de rappel sans modèle propre n'a rien à restaurer. » `% R456`
  - Vérifier au développement que le cas du Générique lui-même (niveau 0, et `invoice_send`) reste juste : sa restauration rend bien le modèle fourni.
  - Ce fichier est dans `main` : la retouche ne dépend pas de l'ordre des fusions avec la 77-19b. Le défaut d'écran lui-même (le succès annoncé) reste à l'issue « Restaurer le défaut sur un niveau de rappel hérité ne fait rien mais s'annonce comme fait ».
  - Phrases courtes (règle du langage clair de l'Epic 77, `scripts/langage-clair.py mesure` sur la plage touchée) ; aucune mention « depuis la version », aucun numéro d'issue dans le corps.
  - La ligne voisine `% R1438` (conflit avec un autre administrateur) reste vraie et ne change pas.
- **Ordre des fusions (recoupement déclaré)** :
  - si la 77-19b entre dans `main` avant ce correctif : le correctif reprend `main` et remplace la phrase R1551 dans le même commit que le code ;
  - si ce correctif entre le premier : la phrase n'existe pas encore dans `main` ; l'orchestrateur déclare à la 77-19b, avant sa fusion, qu'elle doit poser la phrase juste ci-dessus à la place de « Ce défaut est connu et sera corrigé ». Sinon la 77-19b réintroduirait une promesse fausse (règle du 2026-12-05).
  - Dans les deux cas, le contrôle de la revue de code greppe `sera corrigé` et `R1551` dans `docs/manual/` et dans le PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), à la release.
- **Sur `main`**, `premier-demarrage.tex:346` décrit la cascade (« modèle du niveau N → modèle générique → défaut fourni ») : toujours vraie, inchangée. Le manuel utilisateur (`facturation.tex:674-694`) ne parle pas de version : seule R456 change, comme ci-dessus. Le grep de l'axe « manuel » le confirme (`grep -rn "Conflit de version" docs/manual/fr`).
- PDF non commités (régénérés à la release).

## Grep du symptôme (avant chaque passe et au dernier commit)

- `grep -rn "isDefault: true\|is_default = true\|quand .isDefault" crates frontend/src --include=*.rs --include=*.ts --include=*.svelte` : chaque commentaire qui lie `version: null` à `isDefault` seul se corrige (au moins `email_template.rs:159`, `routes/email_templates.rs:40`, `email-templates.types.ts:5-7, 26`).
- `grep -rn "sera corrigé\|défaut est connu" docs/manual` : la phrase de l'ancienne limite ne survit nulle part ; `grep -rn "R1551" docs/manual` ne rend que la règle neuve (§ Tâche « manuel »).
- `grep -rn "Restaurer le défaut" docs/manual/fr` : aucune autre phrase ne promet que la restauration rend toujours le modèle fourni (R456 réécrite).
- `grep -rn "to_effective_override" crates` : deux appelants seulement (l. 127 et 182), tous deux couverts par AC1.

## Recette visuelle

Aucun contrôle visible n'est ajouté ni modifié (badge, boutons, dialogue, messages identiques) : pas de recette visuelle obligatoire. Le test AC5 vérifie le parcours. Une capture de *Rappel 1* enregistré après un Générique personnalisé (toast « Modèle enregistré ») peut accompagner le prompt de revue, sur une base de démonstration, hors dépôt (`kesh-gate-logs/`).

## Recoupements

- **fix-2071** (branche `fix/2071-suppression-niveau-rappel`, en développement ; fiche `fix-2071-suppression-niveau-rappel.md`) : refuse la suppression d'un niveau de rappel tant qu'un modèle d'e-mail **propre** à ce niveau ou à un suivant (`K <= level_number <= M`), ou une facture en cours, en dépend.
  - **Code** : aucun fichier commun. fix-2071 touche `repositories/dunning_levels.rs`, `routes/dunning_levels.rs`, `errors.rs`, les catalogues i18n et `settings/dunning/+page.svelte` ; ce correctif touche `repositories/email_templates.rs` (une fonction), des commentaires, deux fichiers de tests et la spec Playwright des modèles.
  - **Règle** : fix-2071 compte des **lignes** de `email_templates`. Un niveau hérité du Générique n'a pas de ligne, avant comme après ce correctif : il ne bloque pas une suppression, et ce correctif ne change pas ce comptage. Effet d'usage attendu : une fois ce défaut corrigé, créer un modèle propre à un niveau devient facile, donc plus fréquent ; chacun de ces modèles bloquera la suppression de son niveau et des précédents, comme fix-2071 l'a voulu.
  - **Message de fix-2071** : « Rétablissez d'abord le modèle par défaut de ce niveau et des suivants » reste juste ; *Restaurer le défaut* supprime la ligne propre.
  - **Manuel** : les deux correctifs écrivent dans `premier-demarrage.tex`. fix-2071 écrit dans `main` la sous-section *Niveaux de rappel* (l. 336-352 sur `main`) ; ce correctif ne touche que la phrase R1551 de la 77-19b (section des modèles de rappel). Pas de ligne commune ; un conflit de texte reste possible si la 77-19b déplace ces paragraphes : le second arrivé résout dans sa branche.
- **77-19b** (branche `story/77-19b-email-rappels`) : § Tâche « manuel », ordre des fusions. **Inventaire** : la ligne de R1551 de `77-19b-inventaire-regles.md:134` (et la fiche 77-19b, ligne 93) dit aujourd'hui « limite de #2082 », phrase qui « se retire avec la correction ». Elle devra dire que R1551 porte une **règle neuve** (premier enregistrement d'un niveau, niveau qui ne suit plus le Générique, rechargement après un changement du Générique), avec son fichier et sa ligne. Ces fichiers ne sont que sur la branche de la 77-19b : cette fiche ne les écrit pas ; **l'orchestrateur prévient la 77-19b**, avec le message sur l'ordre des fusions.
- **Epic 98 / 100 (charte d'interface)** : l'écran des modèles n'est pas modifié par ce correctif.

## Angles morts assumés et défauts voisins (hors périmètre)

- **Texte hérité affiché périmé dans le même onglet.** Après l'enregistrement ou la restauration du Générique, les niveaux hérités gardent dans l'écran l'ancien texte du Générique jusqu'au rechargement de la page (`templatesMap` n'est rechargé que pour la combinaison active, `+page.svelte:131-139` et `:189-212`). **Ce correctif ne rend pas ce cas inoffensif** : avant lui, enregistrer un tel niveau donnait un 409 qui, par accident, empêchait d'écrire ce texte ; après lui, l'enregistrement passe par l'`INSERT` et **fige le texte affiché, c'est-à-dire l'ancien**, y compris celui d'un Générique que l'administrateur vient de restaurer. Ce texte est celui que l'administrateur voit et enregistre ; les rappels partiront ensuite avec lui. Cas rare, sans effet sur les comptes ni les données : il **s'écrit au manuel** (phrase « rechargez la page » du remplacement de R1551) et **ne se code pas** (règle du 2026-12-04). Le second cas de l'AC5 asserte ce texte enregistré. **Issue voisine** (en cours d'ouverture par l'orchestrateur, numéro à reporter ici) : « un niveau de rappel hérité garde l'ancien texte du Générique jusqu'au rechargement ».
- **« Restaurer le défaut » sur un niveau hérité ne fait rien et l'annonce comme fait.** Issue voisine (en cours d'ouverture par l'orchestrateur, numéro à reporter ici) : « Restaurer le défaut sur un niveau de rappel hérité ne fait rien mais s'annonce comme fait ». La règle est écrite au manuel par la retouche de R456 (§ Tâche « manuel ») ; l'écran reste hors de cette story. Le badge dit *Personnalisé* (`isDefault: false`), le bouton est actif (`disabled={isDefault || submitting}`), le `DELETE` est idempotent sans ligne (`email_templates.rs:403-407`) et l'écran affiche « Modèle par défaut restauré » alors que le niveau sert toujours le Générique. Comportement faux annoncé en succès, sans effet sur les comptes : P2 au barème. **Défaut voisin à ouvrir en issue** par l'orchestrateur ; il se corrigerait par un geste explicite (bouton désactivé, ou badge « Générique » sur un niveau hérité, ce qui demanderait l'information `version: null` que ce correctif rend déjà disponible). Hors de cette story (une issue par story de correction).
- Avant d'ouvrir ces deux issues : recherche `--state all` sur les mots du titre (faite le 2026-12-13 sur « modèle e-mail niveau », « hérité », « générique » : rien de couvrant).

## Notes de version

- **Fixed** — *Modèles d'e-mail* : enregistrer un modèle de rappel propre à un niveau n'est plus refusé par « Conflit de version » quand seul le modèle Générique de la langue est personnalisé, y compris après avoir restauré le Générique dans le même onglet. Aucune migration.

## Fichiers à toucher

- `crates/kesh-db/src/repositories/email_templates.rs` (fonction `to_effective_override` et sa doc ; doc d'en-tête l. 8-11 si elle mentionne la lecture) ;
- `crates/kesh-db/src/entities/email_template.rs` (doc du champ `version`) ;
- `crates/kesh-api/src/routes/email_templates.rs` (doc du champ `version` du DTO) ;
- `frontend/src/lib/features/email-templates/email-templates.types.ts` (commentaires) ;
- `crates/kesh-db/tests/email_templates_repository.rs`, `crates/kesh-api/tests/email_templates_e2e.rs`, `frontend/tests/e2e/email-templates.spec.ts` (tests) ;
- `docs/manual/fr/chapitres/administration/premier-demarrage.tex` (phrase R1551, selon l'ordre des fusions) ;
- `docs/manual/fr/chapitres/utilisateur/facturation.tex` (item R456, l. 694 : les deux cas où le Générique est personnalisé).
- Ne pas toucher : les migrations, la logique de `upsert_override` et de `restore_default`, l'écran `+page.svelte`.

## Dev Notes

- Modules de production touchés : `kesh-db` (une fonction) ; commentaires seulement dans `kesh-api` et le domaine `email-templates` du frontend. Règle de splitting : loin du seuil.
- Estimation : une demi-journée de développement, gates compris (gate complet et E2E sur une place de la station) ; tient avant la coupure de la v0.27.0 si la validation se clôt d'ici au 2026-12-16.
- Après le correctif, aucune `EffectiveEmailTemplate` ne porte la version d'une autre ligne que celle de son niveau : c'est l'invariant que AC1 garde.

## Questions pour Guy

Aucune : la correction (lecture sans version pour un niveau hérité) suit la piste de l'issue et ne demande aucune décision de produit. Les deux défauts voisins (§ Angles morts) ont chacun leur issue, ouverte par l'orchestrateur, et leur règle au manuel.

## Change Log

- 2026-12-13 : fiche rédigée (Opus 5.5) sur décision de Guy du 2026-12-13 ; statut `drafted`, boucle de validation à ouvrir (première passe complète, ni ciblée ni Haiku).
- 2026-12-13 : Validation P1 Sonnet : 0/0/2/4 (rapport `kesh-gate-logs/fix2082/validation-P1.md`), remédiée en un lot. **MEDIUM-1** : § Angles morts corrigé (le correctif fige l'ancien texte affiché au lieu de le refuser ; cas rare, écrit au manuel, non codé) ; phrase « rechargez la page » ajoutée au remplacement de R1551 ; second cas de l'AC5 asserte le texte enregistré ; issue voisine citée par son titre. **MEDIUM-2** : réécriture de R456 (`facturation.tex:694`) sur ses deux cas faux quand le Générique est personnalisé (niveau à modèle propre : il reprend le Générique personnalisé ; niveau sans modèle propre : rien à restaurer), d'après la précision de l'orchestrateur tirée de la revue P3 de la 77-19b ; fichier déclaré ; règle de R1551 limitée à la langue, sans promesse d'avenir, partie « Limite connue~: » pour le rechargement ; issue voisine citée par son titre. **LOW-1** : mutation (b) décrite par `(row.level_number != 0)`. **LOW-2** : ligne d'inventaire de R1551 de la 77-19b déclarée aux Recoupements, prévenue par l'orchestrateur. **LOW-3** : « ce niveau ne suit plus les changements du Générique » au manuel. **LOW-4** : AC4 (a2), `PUT` sans version sur un niveau N qui a sa ligne → 409. Passe P2 à lancer sur un autre modèle que Sonnet.
