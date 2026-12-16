# Story 106-3 : modèles d'e-mail, « Restaurer le défaut » désactivé sur un niveau qui reprend le Générique (#2090)

Status: review

*Fiche rédigée le 2026-12-16 (consignes `kesh-gate-logs/prompts/e105-106-fiche-commun.md`), branche `epic/106-corrections-bugs`. Issue #2090 (bug, P2). Release visée : v0.27.0 si l'epic est prêt, sinon la suivante ; sans migration, contrat de l'API inchangé.*

## Décision de Guy (2026-12-15 au soir, fichier d'epic § *Décisions du Project Lead*)

Le bouton « Restaurer le défaut » est **désactivé** sur un niveau hérité, avec la mention « reprend le modèle générique ». Le second remède de l'issue (un badge qui dise l'héritage) n'est pas retenu. #2091 (le texte d'un niveau hérité reste périmé jusqu'au rechargement) et #2096 (texte du dialogue « Restaurer ») sont **hors de la story** : une issue par story.

## Intention

En tant qu'**administrateur**, je ne veux pas qu'un bouton qui ne change rien annonce « Modèle par défaut restauré ». Sur un niveau de rappel qui n'a pas de texte à lui et reprend le Générique personnalisé, le bouton est grisé et l'écran dit pourquoi.

## Prémisses (lues dans ce worktree)

1. **Ce qu'est un niveau « hérité ».** `to_effective_override` (`crates/kesh-db/src/repositories/email_templates.rs:71-82`) rend, pour un niveau N sans ligne propre mais dont le Générique est personnalisé, le texte du Générique avec `is_default: false` (l. 79) et `version: (row.level_number == requested_level).then_some(row.version)` (l. 78) : donc **`version === null` et `isDefault === false`**. Un niveau sans ligne propre et sans Générique personnalisé rend `to_effective_default` (l. 84…) : `isDefault: true`, `version: null`. Un niveau avec ligne propre : `isDefault: false`, `version` entière. Le serveur ne porte aucun champ « hérité » : **le client le déduit de `!isDefault && version === null`**, couple documenté par `frontend/src/lib/features/email-templates/email-templates.types.ts` (en-tête l. 5-8 et commentaire du champ `version`, l. 27-28 : « Un niveau de rappel sans ligne propre reprend le Générique personnalisé de la langue : `isDefault: false`, mais `version: null` »), et par `crates/kesh-api/src/routes/email_templates.rs:40-42`. Cette distinction existe depuis #2082 (PR #2102, fusionnée dans `main`).
2. **Le défaut.** `+page.svelte` (`frontend/src/routes/(app)/settings/email-templates/+page.svelte`) : `isDefault = current?.isDefault ?? true` (l. 72) ; le bouton est `disabled={isDefault || submitting}` (l. 382). Sur un niveau hérité `isDefault` est faux : le bouton est actif, le badge dit « Personnalisé » (l. 298-305), le dialogue s'ouvre, `submitRestore` (l. 189-213) appelle `restoreEmailTemplateDefault`, puis annonce « Modèle par défaut restauré » (l. 207) alors que rien n'a changé.
3. **Le serveur est idempotent** : `restore_email_template_default` (`crates/kesh-api/src/routes/email_templates.rs:211-231`) rend toujours `204` ; `restore_default` (`crates/kesh-db/src/repositories/email_templates.rs:386-408…`) cherche la ligne propre du niveau (`SELECT … FOR UPDATE`) et, sans ligne (`let Some(row) = existing else`, l. 408), ne supprime rien. **Aucun changement serveur n'est nécessaire** : le défaut est entièrement dans l'écran.
4. **Cas voisins déjà justes.** Niveau par défaut (`isDefault` vrai) : bouton déjà grisé. Niveau 0 (Générique) personnalisé : ligne propre, `version` entière, bouton actif, restauration réelle. `invoice_send` n'existe qu'au niveau 0 (`selectType`, l. 98-99) : jamais hérité.
5. **Après une restauration réelle** d'un niveau qui a sa ligne, `reloadCurrent` (l. 131-139) relit la combinaison : si le Générique est personnalisé, le niveau devient hérité (`version: null`, `isDefault: false`) et le bouton se grise aussitôt, sans code de plus : à vérifier par un test (AC4).
6. **Pas de test de page existant** pour cet écran ; les tests de page voisins suivent le patron de `frontend/src/routes/(app)/invoices/due-dates/due-dates-page.test.ts` (mocks hoistés de `$app/*`, `i18nMsg`, `notify` avant l'import du composant ; une MUTATION nommée par test). L'E2E `frontend/tests/e2e/email-templates.spec.ts` couvre déjà la restauration d'un niveau propre (test l. 113) et pose, par l'API, un Générique personnalisé avant l'écran (test #2082, l. 250-300).
7. **Manuel.** La règle R456 de `docs/manual/fr/chapitres/utilisateur/facturation.tex:705` écrit aujourd'hui le défaut : « Sur ce niveau, le bouton reste actif mais ne change rien : l'écran annonce pourtant une restauration. » Elle devient fausse à la livraison (promesse décrivant l'ancien comportement : à corriger dans la story).
8. **Sans migration, sans changement de contrat** (aucun champ, route ni code d'erreur touché) : version `c`.

## Conception : la correction la plus simple

- Un dérivé `isInherited = !isDefault && current?.version === null` (garde contre `current` absent : faux).
- Le bouton : `disabled={isDefault || isInherited || submitting}`.
- Le bouton et la mention se placent dans un conteneur `flex flex-col gap-1` qui remplace le bouton comme premier enfant de la rangée `flex items-center justify-between` avec « Enregistrer » (`+page.svelte:378-398`) : la mention est **sous le bouton**, **seulement quand `isInherited`**, un texte `data-testid="email-template-inherited-note"` : « Ce niveau reprend le modèle générique » (clé neuve `email-templates-inherited-note`, quatre locales ; le Générique se nomme comme `email-templates-level-generic`). Texte discret (`text-xs text-text-muted`), lié au bouton par `aria-describedby`, **posé seulement quand `isInherited`** (`aria-describedby={isInherited ? '{uid}-inherited-note' : undefined}`, id dérivé de `$props.id()` comme `+page.svelte:32`), pour que le lecteur d'écran dise pourquoi le bouton est inactif.
- **Ni badge, ni dialogue, ni message touchés** (#2096), ni rechargement des niveaux voisins (#2091).

## Critères d'acceptation (chacun avec son test rouge, puis vert)

1. **AC1** : sur un niveau de rappel hérité (`isDefault: false`, `version: null`), le bouton `email-template-restore-button` est désactivé et la mention `email-template-inherited-note` est visible ; le test affirme d'abord que le clic est impossible (bouton `disabled`, le dialogue `email-template-restore-confirm` reste fermé), puis que `restoreEmailTemplateDefault` n'est pas appelé (aucun `DELETE`).
2. **AC2** : sur un niveau qui a sa ligne (`isDefault: false`, `version` entière), le bouton est actif et la mention absente (y compris le niveau 0 personnalisé).
3. **AC3** : sur un niveau par défaut (`isDefault: true`), le bouton reste désactivé et la mention est **absente** (le niveau ne reprend pas le Générique).
4. **AC4** : après une restauration réelle d'un niveau qui a sa ligne, quand le Générique est personnalisé, la relecture rend le niveau hérité : bouton désactivé et mention visible, sans rechargement de page.
5. **AC5** : la mention porte une clé présente dans les quatre catalogues (`fr-CH`, `de-CH`, `it-CH`, `en-CH`) ; les gardes i18n (`i18n-keys.test.ts`, ownership) passent ; sur un niveau hérité, la mention est reliée au bouton par `aria-describedby` (égal à l'`id` de la mention) ; sur les autres états, l'attribut est absent (testé en AC1, AC2, AC3).
6. **AC6** (E2E) : Générique posé par l'API puis écran ouvert, Rappel 1 sans texte propre : le bouton est désactivé et la mention visible ; après enregistrement d'un texte propre au Rappel 1, bouton actif et mention absente. Contrôles par `data-testid` seulement.
7. **AC7** (manuel) : R456 décrit le nouveau comportement (voir tâche « Manuel »).

## Tâches (tests d'abord)

1. **Test de page rouge** : nouveau `frontend/src/routes/(app)/settings/email-templates/email-templates-page.test.ts` (patron `due-dates-page.test.ts`) : mocks de `$lib/features/email-templates` (liste de modèles : Générique FR personnalisé, Rappel 1 hérité, Rappel 2 par défaut, Rappel 3 avec ligne propre) ; AC1 à AC5 (le test d'AC1 affirme `aria-describedby` égal à l'`id` de la mention ; AC2 et AC3 affirment l'absence de l'attribut) ; chaque test nomme sa MUTATION. Un rôle non-Admin n'atteint pas ce code (garde existante `isAdmin`, l. 228) : pas de cas.
2. **Correctif** dans `+page.svelte` : `isInherited`, `disabled`, mention, `aria-describedby`.
3. **i18n** : clé `email-templates-inherited-note` dans les quatre `crates/kesh-i18n/locales/*/messages.ftl`, dans le bloc des clés `email-templates-badge-*` : fr-CH « Ce niveau reprend le modèle générique », de-CH « Diese Stufe übernimmt die allgemeine Vorlage », it-CH « Questo livello riprende il modello generico », en-CH « This level reuses the generic template » (« générique » suit `email-templates-level-generic` : Allgemein, Generico, Generic) ; recompter `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (4326 à la rédaction ; +1 site attendu, à recompter depuis la source) ; fallback français du `msg(...)` identique au catalogue.
4. **E2E** : un test ajouté à `frontend/tests/e2e/email-templates.spec.ts` (AC6), sur le patron du test #2082 : précondition par l'API, restauration des niveaux touchés dans `finally`. Suite E2E complète en local avant le push (CLAUDE.md § E2E).
5. **Manuel** (ci-dessous).
6. **Recette visuelle** : captures du bouton grisé avec sa mention (niveau hérité), du bouton actif (niveau propre), du niveau par défaut ; base de démonstration, thème clair, dans `/home/gcorbaz/devel/kesh-gate-logs/e106/106-3/` ; jointes au Dev Agent Record et au prompt de revue.

## Mutations qui doivent faire rougir les tests

- **M1** : retirer `isInherited` du `disabled` du bouton (retour au code actuel) : AC1 rouge (bouton actif : `toBeDisabled` échoue, le clic ouvre le dialogue).
- **M2** : définir `isInherited = !isDefault` (sans le test `version === null`) : AC2 rouge (le niveau propre est grisé à tort).
- **M3** : définir `isInherited = current?.version === null` (sans `!isDefault`) : AC3 rouge (le niveau par défaut porte la mention).
- **M4** : supprimer la mention ou son `data-testid` : AC1 et AC6 rouges.
- **M5** : retirer la clé d'un des quatre catalogues : AC5 rouge : garde B de `i18n-keys.test.ts` (vitest) et `parity_between_locales` (`crates/kesh-i18n/src/loader.rs:854`, Rust).
- **M6** : retirer `aria-describedby` : le test d'AC1 (attribut égal à l'`id` de la mention) rouge.
- **M7** : poser `aria-describedby` en permanence : AC2 et AC3 rouges (attribut présent hors état hérité).
- **M8** : retirer l'appel `reloadCurrent()` de `submitRestore` : AC4 rouge (le niveau garde sa `version` entière, bouton actif, mention absente).

## Tâche « Manuel » (`docs/manual/fr/…`, `.tex` seulement ; PDF non commités ; DE/IT/EN viendront plus tard)

Une règle s'écrit une fois ; ailleurs on renvoie (consigne de Guy du 2026-12-15).

- **Où vit la règle d'héritage** : elle s'écrit **une fois**, au manuel d'administration, `chapitres/administration/premier-demarrage.tex:188-194` (**R1437**, ordre de la cascade : personnalisé du niveau, puis Générique personnalisé, etc.) et `:198` (**R1551**, « un niveau sans modèle propre affiche le modèle qui s'applique à lui » ; sa limite connue « l'écran peut garder l'ancien texte » couvre désormais aussi l'état du bouton et de la mention, #2091, sans phrase de plus). **R1437 et R1551 ne changent pas.**
- **Où l'on renvoie** : **R456** (`chapitres/utilisateur/facturation.tex:705`), à réécrire par la story, sans annotation, **ne répète plus l'héritage** : elle garde la seule règle du bouton, en **une phrase** qui nomme la condition exacte : « Sur un niveau de rappel qui reprend le Générique personnalisé (voir le manuel d'administration, *Modèles d'e-mail*), le bouton *Restaurer le défaut* est grisé, avec la mention « Ce niveau reprend le modèle générique » ; sur un niveau au modèle fourni, il est grisé aussi, sans mention : il n'y a rien à restaurer » (la mention ne s'affiche que sur un niveau hérité, AC1 et AC3), et renvoie au manuel d'administration, section *Modèles d'e-mail*, pour l'héritage (renvoi nominal : `\ref` ne traverse pas deux documents ; `premier-demarrage.tex:184` renvoie déjà dans l'autre sens). Retirer la phrase « Un niveau qui n'a pas de texte à lui reprend le Générique personnalisé, et l'écran le marque « Personnalisé » » (redite de R1437/R1551) et la phrase « le bouton reste actif mais ne change rien : l'écran annonce pourtant une restauration ». La phrase de R456 sur ce que rend la restauration (Générique s'il est personnalisé, sinon modèle fourni) reste, elle est la règle de la restauration.
- **Ce qui est restauré, et vers quoi** (le dialogue annonce le modèle d'origine, #2096) : **hors story**, la règle R456 le dit déjà (« rend le Générique s'il est personnalisé, sinon le modèle fourni du niveau »).
- Aucune autre règle nouvelle ; `chapitres/administration/premier-demarrage.tex:245` (R1289) parle de supprimer un niveau de rappel, pas de ce bouton : inchangé.
- Contrôle : `grep -rnF "le bouton reste actif mais ne change rien" docs/manual/fr` (zéro ligne attendue ; le motif court « reste actif » rend aussi `facturation.tex:806` et `reconciliation-bancaire.tex:205`, sans rapport) et le PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ne doivent plus rendre l'ancienne phrase : le contrôle se joue sur un PDF **régénéré localement** (`make fr`, non commité ; le PDF commité est antérieur et ne contient pas l'ancienne phrase, le grep y est vert par construction), avec une sonde positive sur la phrase nouvelle (`grep -rn "Ce niveau reprend le modèle générique" docs/manual/fr` : une seule ligne, R456) ; `grep -rn "Un niveau qui n'a pas de texte à lui" docs/manual/fr` : zéro ligne (la redite de R1437/R1551 a quitté R456). Les locutions de R1437/R1551 ne servent pas de sonde : ni l'une ni l'autre ne porte « reprend le Générique ».

## Modules touchés

Deux : frontend `routes/(app)/settings/email-templates` (production : un fichier) et `kesh-i18n` (catalogues) ; plus tests, E2E, manuel. **Moins de cinq : pas de splitting.**

## Angles morts assumés et défauts voisins (hors périmètre)

- **#2091** : après l'enregistrement ou la restauration du Générique, un niveau hérité déjà chargé garde l'ancien texte, **et donc aussi son ancien état** (la mention et le bouton grisé peuvent persister, ou manquer, jusqu'au rechargement de la page). Aucune donnée n'est faussée : le serveur est la référence et l'envoi lit `get_effective`. Reste en réserve de l'epic ; si Guy l'accorde, elle entre dans cette story seulement avec son accord.
- **#2096** : le texte du dialogue et du message « Modèle par défaut restauré » sur un niveau qui a sa ligne : epic de nettoyage.
- **Brouillon sur un niveau hérité** (cas rare, ne fausse ni comptes ni données) : aujourd'hui « Restaurer » sur un niveau hérité jette, par le rechargement, un brouillon non enregistré (`reloadCurrent` → `syncDraftFromTemplate`) ; grisé, il ne le fait plus, comme sur un niveau par défaut. Angle mort assumé, non codé ; pas de phrase au manuel (le texte non enregistré se perd en quittant l'écran, règle générale).
- **Écran périmé face à une autre session** (niveau affiché hérité alors qu'un autre administrateur lui a donné un texte : bouton grisé jusqu'au rechargement ; l'inverse rejoue l'ancien faux « restauré ») : même classe que #2091, couvert par la limite de R1551 (« Rechargez la page »), non codé.
- **Focus après une restauration réelle** (cas rare, sans effet sur les données) : le dialogue rend le focus au bouton, devenu désactivé quand le niveau repasse hérité (AC4), comme aujourd'hui sur un niveau qui repasse au défaut. Angle mort assumé, non codé.
- **Pas de champ `inherited` côté serveur** : le client déduit l'héritage de `isDefault`/`version` (prémisse 1). Un champ explicite changerait le contrat de l'API : non retenu (cas simple, couple documenté).

## Notes de version

Modèles d'e-mail : sur un niveau de rappel qui n'a pas de texte à lui et reprend le modèle Générique, le bouton « Restaurer le défaut » est désormais grisé, avec la mention « reprend le modèle générique », au lieu d'annoncer une restauration qui ne change rien. Aucune migration ; aucun changement de l'API.

## Questions pour Guy

Aucune : la décision est prise (2026-12-15). Question de périmètre, non bloquante : prendre #2091 dans cette story (même écran, même fichier, petite) ou la laisser en réserve ; **recommandation** : la laisser en réserve (une issue par story, règle de l'epic).

## Change Log

- 2026-12-16 : fiche rédigée (`drafted`), validation adversariale à suivre par un autre agent.
- 2026-12-16 : **Validation P1 (Opus) : 0/0/2/5.** Prémisses relues au code et au manuel, toutes vraies. M-1 : `premier-demarrage.tex:188-194` (R1437) et `:198` (R1551) disent déjà l'héritage, R456 le répétait ; la règle vit en R1437/R1551, R456 ne garde que le bouton et renvoie (consigne de Guy du 2026-12-15) ; limite de R1551 étendue à l'état du bouton, sans phrase. M-2 : AC5 couvert par le test d'AC1 (`aria-describedby` égal à l'id), tâche 1 étendue à AC1-AC5, M6 réécrite. L-1 : citation corrigée (`email-templates.types.ts` l. 5-8 et 27-28 ; fichier de 46 lignes). L-2 : `aria-describedby` conditionnel, absence testée (AC2, AC3), M7. L-3 : M8 (retrait de `reloadCurrent()`, `+page.svelte:208-212`). L-4 : contrôle sur PDF régénéré, sonde positive. L-5 : deux angles morts écrits, non codés. Passe suivante : ciblée, sur ce seul commit (patch de fiche, aucun code).
- 2026-12-16 : **Validation P2 (Sonnet) : 0/0/1/5.** Prémisses relues, toutes vraies. M-1 : `facturation.tex:705` (R456) ; AC3 (l. 37) : un niveau par défaut est grisé sans mention ; la phrase de R456 nomme désormais la condition (niveau qui reprend le Générique personnalisé, mention ; niveau au modèle fourni, grisé sans mention), une phrase, renvoi nominal au manuel d'administration. L-1 : `grep "reprend le Générique" docs/manual/fr` ne rend que `facturation.tex:705` (ni R1437 ni R1551) ; contrôle remplacé par une sonde positive et un grep à zéro ligne. L-2 : AC1 affirme `disabled` et dialogue fermé avant l'absence d'appel ; M1 reformulée. L-3 : `+page.svelte:378-395` *(annotation du 2026-12-16, P3 : la rangée va jusqu'à `:398`)*, rangée `flex justify-between` ; mention sous le bouton, conteneur `flex-col`. L-4 : textes DE/IT/EN donnés (`messages.ftl` : `email-templates-level-generic` l. 2972, 2970, 2977) ; M5 nomme `parity_between_locales` (`loader.rs:854`) et la garde B. L-5 : angle mort écrit, non codé. Passe suivante : ciblée, sur ce seul commit (patch de fiche).
- 2026-12-16 : **Validation P3 (Haiku, ciblée sur e7d58ed5d) : 0/0/1/2.** Corrigés par l'orchestrateur, texte seul, prémisses relues : M-1, le contrôle de manuel cherchait « reste actif », qui rend aussi `facturation.tex:806` et `reconciliation-bancaire.tex:205` (grep -rnF relu) : il cherche désormais la phrase entière ; L-1, la rangée de boutons va de `+page.svelte:378` à `:398` (lu) ; L-2, R456 « à réécrire par la story » (le manuel n'est pas encore modifié). Une passe ciblée P4 (Sonnet) suit, le MEDIUM l'imposant.
- 2026-12-16 : **Validation P4 (Sonnet, ciblée sur 4bc1973bb) : 0/0/0/2**, texte du Change Log seul, corrigé par l'orchestrateur et vérifié par grep, sans passe de plus : L-1, l'entrée P2 avait été réécrite par un remplacement global, rétablie avec une annotation datée ; L-2, ordre chronologique des entrées P2/P3 rétabli. **Validation terminée** : P1 (Opus, complète) 0/0/2/5, P2 (Sonnet, complète) 0/0/1/5, P3 (Haiku, ciblée) 0/0/1/2, P4 (Sonnet, ciblée) 0/0/0/2 ; tendance décroissante, aucun reclassement. Statut `ready-for-dev`.

## Dev Agent Record

- Étape 0 : `git merge --no-ff origin/epic/106-corrections-bugs` : « Déjà à jour » (tête 3659127fa). Prémisses relues dans l'arbre : `disabled={isDefault || submitting}` (l. 382 d'origine), `isDefault = current?.isDefault ?? true` (l. 72), `reloadCurrent` appelé en l. 211 de `submitRestore` ; rien n'a bougé.
- Fichiers : `frontend/src/routes/(app)/settings/email-templates/+page.svelte` (`isInherited`, `disabled`, mention, `aria-describedby`), `email-templates-page.test.ts` (nouveau, AC1-AC4), clé `email-templates-inherited-note` dans les quatre `messages.ftl`, `i18n-keys.test.ts` (`sitesTotal` 4326 puis 4327, recompté par le test), `frontend/tests/e2e/email-templates.spec.ts` (AC6), `docs/manual/fr/chapitres/utilisateur/facturation.tex` (R456 réécrite, une phrase, renvoi au manuel d'administration).
- Ce qui a tourné : tests de page rouges puis verts (4/4) ; `vitest run src/lib/shared` vert (55 fichiers, dont `i18n-keys` et `e2e-selecteurs-traduits`) ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; M1 à M4, M6, M7, M8 jouées (rouges comme prévu, restaurées, fichier touché) ; M5 : `parity_between_locales` rouge (« absente de ItCh »), restauré, vert.
- Note (corrigée après la revue P1) : `fireEvent.click` passe par `dispatchEvent` et traverse `disabled` dans jsdom ; `HTMLElement.click()` le respecte. AC1 appelle donc `bouton.click()` puis affirme aucun dialogue et aucun appel de restauration (M1 rejouée : rouge).
- Pile locale (rattrapage demandé par l'orchestrateur) : base `kesh_106_3`, backend `cargo run` sur le port 3163 (`KESH_TEST_MODE=true`, `KESH_COOKIE_SECURE=false`), SPA buildée, runner sous `LANG=fr_CH.UTF-8`. `email-templates.spec.ts` en entier : **12 passed** (dont AC6, test #2090). Backend arrêté par son PID réel (celui qui écoutait sur 3163, vérifié par `cwd` et `environ`).
- Recette visuelle : captures dans `/home/gcorbaz/devel/kesh-gate-logs/s106-3/captures/` (hérité grisé avec mention, modèle fourni grisé sans mention, Générique personnalisé actif, Rappel 3 propre actif), page `/home/gcorbaz/devel/kesh-gate-logs/s106-3/avant-apres.html`. Le script de capture était un spec temporaire, retiré.
- Non fait : PDF non régénérés (contrôle de manuel par grep sur `.tex` : ancienne phrase absente, nouvelle présente une fois).

- 2026-12-16 : **Revue de code P1 (Opus) : 0/0/0/3, LOW corrigés en un lot.** L-1 : AC1 clique avec `click()` ; L-3 : `items-start` sur le conteneur du bouton ; L-2 : captures reprises après le fondu (`opacity` 0.5 attendue), E2E rejoué : 13 passed (12 de la spec plus le script de capture, retiré). Vitest de la page 4/4, `npm run check` 0 erreur, ownership PASS.
