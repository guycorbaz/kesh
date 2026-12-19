# Story 110-7 : Société et réglages (lot sans risque)

Status: drafted

*Fiche rédigée le 2026-12-19 (Sonnet 5.5), workflow `bmad-create-story`, sur `epic/110-corrections-0271`. Étape 0 faite : les huit issues et leurs commentaires relus (`gh api`, lecture seule), chaque symptôme cherché au code (`frontend/src/routes/(app)/settings/+page.svelte`, `features/settings/`, `features/mcp-server/McpSettingsSection.svelte`) et aux manuels (sources `.tex`). Rien n'a été compilé ni exécuté : aucun des tests ci-dessous n'a encore été vu rouge. Lot **sans risque** : frontend seulement, **aucune migration, aucun changement de l'API, aucun Rust**. Une issue qui révélerait en cours de route un vrai défaut sort du lot et suit son propre chemin.*

## Story

En tant qu'administrateur de Kesh qui règle la société et le serveur MCP,
je veux que l'avis d'un conflit de version se lise et s'annonce au lecteur d'écran champ par champ, qu'il disparaisse quand le champ qu'il décrit a été retouché, que la liste des comptes bancaires et la borne du verrou des livres ne restent pas périmées, et que l'écran MCP distingue ce qui est enregistré de ce qui est coché,
afin que ce que l'écran affiche ne contredise jamais ce que je viens de faire.

## Ce qui se lit au code

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1011** | P4 | Vraie. `CompanyConflictNotice.svelte:55-72` : la région vive (`role="status"`) du bloc ne contient que deux phrases génériques ; les valeurs « Enregistré entre-temps : … » sont des `<p>` sous les champs (`:41-50`), hors de la région. | **retenue** (§ 1) |
| **#997** | P4 | Vraie. Les lignes (`:41-50`) n'ont pas d'`id` ; aucun champ de `+page.svelte` (l. 936-1190) ne porte `aria-describedby` vers elles. | **retenue** (§ 1, avec #1011 : même composant) |
| **#991** | P4 | Vraie. `conflictNotice(conflict, stored)` (`company-conflict.ts:207-216`) est calculé une fois, dans `reloadAfterConflict` (`+page.svelte:159-165`) ; rien ne le recalcule quand le champ change. | **retenue** (§ 2) |
| **#1014** | P4 | Vraie. `adoptCompany` (`+page.svelte:243-258`) ne prend `full` (donc `bankAccounts`) que si la société est adoptée ; sinon `reloadAfterConflict` jette la liste lue (`:149`). `bankAccounts` n'est lu qu'au chargement et par cette relecture (`:1280`). | **retenue** (§ 3) |
| **#1129** | P4 | Vraie. `const maxLockDate = dayBefore(todayInZurich())` (`+page.svelte:816`) est évalué une fois, à l'initialisation ; utilisée aux `max=` des l. 1356 et 1379. Effet : plus restrictif que le serveur, jamais plus permissif. | **retenue** (§ 4) |
| **#804** | P4 | Vraie. `McpSettingsSection.svelte:208-216` lit `lus.enabled` (enregistré), la case est liée à `actif` (l. 205). Le manuel l'a aligné sur ce comportement (`le-serveur-mcp.tex:299`). | **retenue** (§ 5) |
| **#1013** | P3 | **Vraie** : `company-conflict.ts:174-181`, `Math.max(current.seq, incoming.seq)` ; le scénario de l'issue (relecture seq 5 v3, bloc seq 2 v4, verrou seq 4 v4) refuse bien la réponse du verrou (4 < 5). Mais cas **rare** (trois requêtes de la même page en vol à la fois, réponses dans le désordre), **affichage seul**, jusqu'au rechargement ; le `Math.max` a été posé exprès en revue P4 (E4-2), test épinglé `company-conflict.test.ts:38`. | **sort du code** : angle mort assumé + une phrase au manuel (§ 6, Q1) |
| **#1001** | P4 | **Atteignable, mais étroit.** La restauration réinsère `companies` avec sa version d'alors (`backup.rs`) ; le jeton d'accès JWT n'est pas révoqué (`middleware/auth.rs:81-185`, sans état), il vit jusqu'à `jwt_expiry` (15 min par défaut, `config.rs:209`) ; les jetons de renouvellement sont invalidés (manuel `sauvegarde-et-restauration.tex:874`). Un second onglet resté ouvert sur Société peut donc, au plus 15 minutes, voir la garde de monotonie écarter ses réponses. Aucune donnée perdue. | **sort du code** : phrase au manuel (§ 6, Q1) |

Aucune des huit n'est déjà corrigée dans `main`.

## § 1 — #1011 et #997 : l'avis se lit et s'annonce champ par champ

**Correctif.** Un seul composant, `CompanyConflictNotice.svelte`, deux ajouts.

1. **#997** : une fonction pure `conflictLineId(testid, kind, field)` dans `company-conflict.ts` (`<testid>-<kind>-<slug>`, même kebab-case que les `data-testid`). La ligne d'un champ prend cet `id` ; chaque champ de `+page.svelte` (dix : `name`, `ideNumber`, `email`, `phone`, `website`, `street`, `building`, `postalCode`, `city`, `country`) porte `aria-describedby={describedBy(notice, 'name')}` où `describedBy` rend l'`id` de la ligne **tant qu'elle est affichée**, `undefined` sinon. Le champ garde ses autres `aria-describedby` s'il en a (à relever à la lecture de chaque champ ; `Input` transmet `restProps`).
2. **#1011** : dans la région vive du bloc (`role="status"`), une liste `sr-only` qui nomme chaque champ en conflit ou repris avec sa valeur : « *Nom du champ* — enregistré entre-temps : *valeur* » / « *Nom du champ* — repris de l'enregistrement entre-temps : *valeur* ». Le composant reçoit une prop `labels: Record<string, string>` (le libellé traduit de chaque champ, que la page a déjà). **Deux clés neuves** par locale (quatre locales, `crates/kesh-i18n/locales/*/messages.ftl`), variables par le troisième argument d'`i18nMsg` (jamais `.replace()`, règle du composant) : `settings-company-conflict-changed-named`, `settings-company-conflict-merged-named`. La liste est `sr-only` : l'œil voit toujours les lignes sous les champs, le lecteur d'écran entend les valeurs nommées dans l'annonce du bloc ; rien n'est dit deux fois (les lignes sous les champs ne sont pas vives).

**Tests (rouges d'abord).**
- `CompanyConflictNotice.test.ts` (fichier neuf, avec `render` de `@testing-library/svelte`) : (a) région vive d'un bloc avec un champ en conflit et un champ repris : elle contient les deux libellés nommés et leurs valeurs ; sans le correctif, elle ne contient que les deux phrases génériques. (b) la ligne d'un champ porte l'`id` de `conflictLineId`.
- `company-conflict.test.ts` : `conflictLineId` (kebab-case, `postalCode` → `postal-code`).
- `settings-page.test.ts` (bloc « conflit de version », `:610`) : après un 409 d'adresse, le champ `postalCode` en conflit a `aria-describedby` égal à l'`id` de sa ligne, et l'`id` existe dans le document ; sans conflit, aucun `aria-describedby` parasite. Un test de chaque autre bloc est inutile : la prop est posée par le même helper aux dix champs ; une **garde par lecture de source** (modèle des gardes de `frontend/src/lib/shared/`) vérifie que chaque `<CompanyConflictNotice … field="x">` de la page a son champ `x` avec un `aria-describedby` (inventaire clos : dix sites).
- `i18n-keys.test.ts` : `sitesTotal` recompté depuis la source, deux clés par locale vérifiées par le test de parité existant.

## § 2 — #991 : la ligne ne survit pas à la retouche du champ

**Correctif.** `CompanyConflictNoticeState` gagne `input: Record<string, string>` (la valeur du champ **au moment** de l'avis : `conflict.input`, déjà calculé par `companyEditConflict`). Une fonction pure `visibleNotice(notice, current, normalizers)` dans `company-conflict.ts` retire de `changed` et `merged` tout champ dont la valeur courante, normalisée comme `companyEditConflict`, **diffère** de `notice.input[f]` ; elle rend `null` s'il ne reste rien. La page passe `visibleNotice(nameConflict, { name: nameValue }, {})` etc. aux `CompanyConflictNotice` (dix lignes et cinq avis de bloc ; les valeurs courantes sont celles que `companyBlocksDirty()` lit déjà, l. 782-796). La ligne revient si l'on rétablit la valeur : c'est voulu, elle décrit alors de nouveau le champ.

**Ce que ça ne change pas** : le second envoi, ses règles et le 409 suivant (tout ce qui est dans `companyEditConflict` reste intact) ; seul l'affichage suit la saisie. L'avis de bloc « enregistrer de nouveau remplacera les valeurs indiquées sous les champs » disparaît avec la dernière ligne qu'il annonce (il décrit ces lignes).

**Tests.** `company-conflict.test.ts` : `visibleNotice` (champ inchangé : gardé ; champ retouché : retiré ; tous retirés : `null` ; normalisation : `Rue Test ` rogné égale `Rue Test`, IDE écrit autrement égal) ; `settings-page.test.ts` : après un 409 d'adresse, la ligne « Enregistré entre-temps » est présente, **taper** dans le champ la fait disparaître (sans le correctif elle reste), la remettre à sa valeur la fait revenir.

## § 3 — #1014 : la liste des comptes bancaires suit sa propre séquence

**Correctif.** Les comptes bancaires ne dépendent pas de la version de la société : ils ont leur propre séquence, `bankSeq` (0 au chargement). Un helper `adoptBankAccounts(full, seq)` dans `+page.svelte` : si `seq >= bankSeq`, `data = { ...data, bankAccounts: full.bankAccounts }` et `bankSeq = seq`. Il est appelé (a) par `adoptCompany` à la place de l'affectation `data = full` (la société vient de la règle, les comptes du helper), et (b) par `reloadAfterConflict` **quand la société relue est refusée**. Ainsi une relecture refusée pour sa version met quand même la liste à jour, et une relecture adoptée plus ancienne que des comptes plus frais ne les écrase pas.

**Test.** `settings-page.test.ts` : chargement avec le compte A ; 409 sur l'adresse, relecture différée (promesse tenue) ; un succès d'un autre bloc (version 10) passe avant ; la relecture rend la version 9 avec les comptes A et B ; on attend la liste : **B affiché**. Sans le correctif, la liste garde A. Test réciproque : une relecture plus ancienne (seq inférieure) ne remplace pas une liste plus fraîche.

## § 4 — #1129 : la borne du verrou se recalcule à l'usage

**Correctif.** `maxLockDate` devient un `$state` initialisé comme aujourd'hui, et se **recalcule à l'entrée dans chacun des deux champs de date** (`onfocus`, que `Input` transmet par `restProps`, l. 1356 et 1379) et **à l'envoi** (`submitLock`, `submitUnlock`). Pas de minuterie. Le serveur reste l'autorité (`booksLockBoundNotPast`).

**Test.** `settings-page.test.ts`, bloc « borne du verrou la nuit » (`:336`, `pinTimeZone('Europe/Zurich')`, temps simulé) : la page s'ouvre le 10 mars à 23 h 50 (borne : 9 mars) ; le temps avance à 00 h 30 le 11 ; `focus` sur le champ : `max` vaut le 10 mars. Sans le correctif, il garde le 9.

## § 5 — #804 : l'écran MCP distingue l'enregistré de ce qui est coché

**Correctif.** Quand `actif !== lus.enabled`, une seconde ligne, **sous** la phrase d'état enregistré (qui ne change pas), dit « Modification non enregistrée : le serveur sera activé à l'enregistrement. » / « … désactivé … » (`data-testid="mcp-server-state-pending"`, `role="status"` posé dès l'ouverture, vide, comme l'avis de la société). Deux clés neuves par locale (`mcp-server-state-pending-on`, `mcp-server-state-pending-off`). La ligne disparaît à l'enregistrement (`remplir` met `lus` à jour) et si l'on décoche de nouveau.

**Tests.** `McpSettingsSection.test.ts` : serveur désactivé, on coche : la ligne « sera activé » paraît **et** la phrase « Désactivé : … » reste (c'est l'état réel) ; on décoche : elle disparaît ; on enregistre (réponse `enabled: true`) : la phrase d'état passe à « Activé : … » et la ligne disparaît. Sans le correctif, rien ne paraît au cochage. Cas inverse (serveur activé, on décoche) : « sera désactivé ».

## § 6 — #1013 et #1001 : écrits, non codés (décision de Guy du 2026-12-04, Q1)

- **#1013** : l'écran peut afficher « Aucun verrou » après la pose d'une borne, si trois requêtes de la même page sont en vol à la fois et reviennent dans un ordre précis ; l'effet dure jusqu'au rechargement et ne touche ni les livres ni les données (le verrou ne porte aucune version). Le coder rouvre la règle `adoptionDecision`, que quatre passes de revue de la 34-6 ont réglée (le `Math.max` est un choix de la P4) : risque de recyclage pour un cas qui ne fausse rien. **Variante simple si Guy préfère du code** : après un succès de verrou ou de levée dont `adoptCompany` rend `false`, relire la société (`fetchCompanyCurrent`) avec une séquence neuve, ce qui ne touche pas la règle pure ; test : le scénario de l'issue, « Aucun verrou » ne reste pas affiché.
- **#1001** : une phrase au manuel, au chapitre de la société (`facturation.tex`, § *Une modification de la société faite entre-temps*, `sec:conflit-societe`) : *« Après une restauration, la version de la société peut être plus basse que celle qu'un onglet resté ouvert affiche : rechargez les onglets ouverts avant de modifier la société. »* À rapprocher de `sauvegarde-et-restauration.tex:874` (qui dit déjà que les sessions prennent fin au plus tard à l'échéance du jeton d'accès) par un renvoi, sans répéter la règle.
- **Pour #1013** la phrase du manuel (même section) : *« Après un enregistrement et un verrouillage lancés presque en même temps, l'écran peut tarder à montrer la borne posée : rechargez la page. »* La fiche déclare ce cas **angle mort assumé**.
- Ces deux issues se ferment à la release avec la preuve (phrase au manuel, ligne citée) si Guy accepte Q1 ; sinon #1013 entre au lot par la variante simple.

## Critères d'acceptation

1. **AC-1 (#1011)** : la région vive d'un bloc de la société en conflit contient chaque champ nommé avec sa valeur, dans les quatre locales.
2. **AC-2 (#997)** : chaque champ de la société qui a une ligne d'avis la désigne par `aria-describedby`, tant qu'elle est affichée.
3. **AC-3 (#991)** : retoucher un champ retire sa ligne d'avis (et l'avis de bloc quand plus aucune ne reste) ; rétablir la valeur la fait revenir ; aucun envoi ne change.
4. **AC-4 (#1014)** : une relecture refusée pour sa version met à jour la liste des comptes bancaires ; une relecture plus ancienne ne l'écrase pas.
5. **AC-5 (#1129)** : la borne `max` du verrou et du déverrouillage est la veille du jour de Zurich **au moment** où l'on entre dans le champ ou où l'on envoie.
6. **AC-6 (#804)** : cocher ou décocher « Serveur activé » affiche une ligne « sera activé / désactivé à l'enregistrement » ; la phrase d'état enregistré ne change qu'à l'enregistrement.
7. **AC-7 (#1013, #1001)** : les phrases du § 6 sont au manuel ; #1013 est déclaré angle mort assumé (ou traité par la variante simple si Guy le décide).
8. **AC-8** : aucune règle de `companyEditConflict`, de `sameBlockValues` ni d'`adoptionDecision` ne change (sauf variante simple de #1013, qui n'y touche pas non plus).
9. **AC-9 (manuel)** : chaque règle visible nouvelle est écrite une fois (§ Manuel).

## Tâches (tests rouges d'abord)

- [ ] **T0** — Étape 0 du dev : relire les lignes citées de la tête de la branche (les numéros dérivent) ; confirmer que `Input` transmet `onfocus` et `aria-describedby` (`restProps`).
- [ ] **T1** — Tests rouges : § 1 (`CompanyConflictNotice.test.ts`, `company-conflict.test.ts`, page, garde par source), § 2, § 3, § 4, § 5. Les voir échouer pour la bonne raison avant d'écrire le correctif ; consigner chaque échec au Dev Agent Record.
- [ ] **T2** — Correctifs : `company-conflict.ts` (`conflictLineId`, `visibleNotice`, champ `input` de l'état d'avis), `CompanyConflictNotice.svelte`, `+page.svelte` (dix `aria-describedby`, `visibleNotice`, `bankSeq`, `maxLockDate`), `McpSettingsSection.svelte`.
- [ ] **T3** — i18n : quatre clés par locale (deux § 1, deux § 5), ordre et ton des fichiers existants, `sitesTotal` recompté, `npm run lint-i18n-ownership`.
- [ ] **T4** — Manuel (§ Manuel) et Notes de version.
- [ ] **T5** — Recette visuelle (§ ci-dessous).
- [ ] **T6** — Gate et E2E (§ Gate) ; une revue de la story par le protocole complet (premier passage jamais ciblé).

## Recette visuelle

Base de **démonstration jetable** (jamais celle du NAS, `~/kesh/` en lecture seule), thème clair, captures dans `kesh-gate-logs/e110/110-7/` (hors dépôt), jointes au Dev Agent Record et au prompt de revue :

1. Société, adresse après un 409 : lignes « Enregistré entre-temps » et « Repris… » sous les champs, avis de bloc ; puis le même écran après avoir retouché un champ (sa ligne a disparu) ; puis après l'avoir rétabli (elle revient).
2. Société, deux états de l'avis de bloc : avec un champ en conflit, avec un champ seulement repris.
3. Serveur MCP : désactivé, case décochée ; case cochée non enregistrée (phrase « Désactivé » **et** ligne « sera activé ») ; après enregistrement (« Activé »).
4. Le verrou des livres : l'écran ne change pas d'aspect ; la capture est celle du champ ouvert (borne lue dans l'outil de développement, indiquée en légende).
5. Le contenu de la région vive (`sr-only`) ne se photographie pas : il se prouve par le test (a) du § 1 ; une capture de l'arbre d'accessibilité du navigateur le complète si disponible.

## Manuel

Une règle s'écrit une fois ; ailleurs on renvoie (décision de Guy du 2026-12-15).

- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, § *Une modification de la société faite entre-temps* (`sec:conflit-societe`, l. 450 et suivantes) : (i) une ligne d'avis disparaît quand vous modifiez le champ qu'elle décrit, et revient si vous le rétablissez ; (ii) un lecteur d'écran entend les valeurs nommées avec l'avis du bloc ; (iii) les deux phrases du § 6. Les chapitres `comptes-bancaires.tex:207`, `carnet-d-adresses.tex:81` et `comptabilite-analytique.tex:49` renvoient à cette section : **ne pas les modifier** (ces écrans n'ont pas changé ; la règle (i) ne vaut que pour la société, à dire).
- `docs/manual/fr/chapitres/administration/le-serveur-mcp.tex:299` : la phrase « Ce n'est qu'après l'enregistrement que le texte sous la case passe de … à … » reste vraie ; ajouter que, **avant** l'enregistrement, une ligne signale la modification non enregistrée.
- Le chapitre qui décrit le verrou des livres (à localiser : `grep -rn "Verrouiller" docs/manual/fr/chapitres`) : « la dernière date proposée est la veille du jour de Zurich, relevée quand vous entrez dans le champ ».
- Les quatre manuels sont tenus par les gardes de cohérence : DE, IT et EN suivent la politique en vigueur (traductions plus tard). PDF régénérés à la release, jamais commités ici.

## Gate

Frontend, depuis `/home/gcorbaz/devel/kesh-e110/frontend` (via `scripts/mem-guard.sh`, verrou de gate) :
- `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` ;
- E2E des specs touchées : `company-name.spec.ts`, `company-address.spec.ts`, `company-contact-details.spec.ts`, `company-ide.spec.ts`, `company-name-header.spec.ts`, `mcp-server.spec.ts` (la phrase d'état) ; si un spec dépend du texte « Désactivé » sous la case, l'adapter dans la story ;
- **gate complet seulement si du Rust change** (aucun n'est prévu) ; E2E complet à la clôture de la story, comme l'impose l'epic. Un rouge s'écarte contre `docs/testing.md` § *Les échecs attendus*, rejoué sur `main` avant d'être classé.

## Notes de version (assemblées à la release)

Corrigé — Société : l'avis d'un conflit de version est lu par le lecteur d'écran avec le nom de chaque champ et ses valeurs, relié au champ ; il disparaît quand on retouche le champ qu'il décrit. La liste des comptes bancaires reste à jour après une relecture. La borne du verrou des livres suit la date du jour. Serveur MCP : une case cochée mais non enregistrée est signalée sous la case. Manuel : deux cas rares écrits (restauration avec onglet ouvert ; enregistrement et verrouillage simultanés). Aucune migration.

## Questions pour Guy

**Q1. #1013 et #1001 : écrits, non codés ?** Je recommande de ne pas coder #1013 (cas rare, affichage seul, règle déjà réglée par quatre passes) ni #1001 (au plus 15 minutes après une restauration, avec un onglet resté ouvert), et de les fermer à la release avec une phrase au manuel chacun (décision du 2026-12-04). Si tu veux #1013 en code, la variante simple est au § 6 (relire après un verrou), sans toucher à `adoptionDecision`.

**Q2. #804 : le libellé.** Je propose « Modification non enregistrée : le serveur sera activé / désactivé à l'enregistrement », en ligne séparée sous l'état enregistré, plutôt que de réécrire la phrase d'état. Dis-moi si tu préfères la forme « Désactivé — sera activé à l'enregistrement » de l'issue ; la fiche suit la recommandation sans réponse.

## Dev Agent Record

*(vide : à remplir au développement)*

## Change Log

- 2026-12-19 — Fiche rédigée (Sonnet 5.5) : huit issues relues au code, six retenues (#1011, #997, #991, #1014, #1129, #804), deux écrites au manuel au lieu de code (#1013, #1001) ; aucune déjà corrigée ; deux questions pour Guy.
