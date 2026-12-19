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
| **#1011** | P4 | Vraie. `CompanyConflictNotice.svelte:54-77` : la région vive (`role="status"`) du bloc ne contient que deux phrases génériques ; les valeurs « Enregistré entre-temps : … » sont des `<p>` sous les champs (`:37-50`), hors de la région. | **retenue** (§ 1) |
| **#997** | P4 | Vraie. Les lignes (`:37-50`) n'ont pas d'`id` ; aucun champ de `+page.svelte` (l. 936-1190) ne porte `aria-describedby` vers elles. | **retenue** (§ 1, avec #1011 : même composant) |
| **#991** | P4 | Vraie. `conflictNotice(conflict, stored)` (`company-conflict.ts:211-219`) est calculé une fois, dans `reloadAfterConflict` (`+page.svelte:164`) ; rien ne le recalcule quand le champ change. | **retenue** (§ 2) |
| **#1014** | P4 | Vraie. `adoptCompany` (`+page.svelte:243-258`) ne prend `full` (donc `bankAccounts`) que si la société est adoptée (`:252`) ; sinon `reloadAfterConflict` jette la liste lue (`:155`). `bankAccounts` n'est lu qu'au chargement (`:756`) et par cette relecture ; affiché `:1280`. | **retenue** (§ 3) |
| **#1129** | P4 | Vraie. `const maxLockDate = dayBefore(todayInZurich())` (`+page.svelte:816`) est évalué une fois, à l'initialisation ; utilisée aux `max=` des l. 1356 et 1379. Effet : plus restrictif que le serveur, jamais plus permissif. | **retenue** (§ 4) |
| **#804** | P4 | Vraie. `McpSettingsSection.svelte:208-216` lit `lus.enabled` (enregistré), la case est liée à `actif` (l. 205). Le manuel l'a aligné sur ce comportement (`le-serveur-mcp.tex:299`). | **retenue** (§ 5) |
| **#1013** | P3 | **Vraie** : `company-conflict.ts:181-188`, `Math.max(current.seq, incoming.seq)` (l. 187) ; le scénario de l'issue (relecture seq 5 v3, bloc seq 2 v4, verrou seq 4 v4) refuse bien la réponse du verrou (4 < 5). Mais cas **rare** (trois requêtes de la même page en vol à la fois, réponses dans le désordre), **affichage seul**, jusqu'au rechargement ; le `Math.max` a été posé exprès en revue P4 (E4-2), tests épinglés `company-conflict.test.ts:24-38`. | **sort du code** : angle mort assumé + une phrase au manuel (§ 6, décision de l'orchestrateur) |
| **#1001** | P4 | **Atteignable, mais étroit.** La restauration réinsère `companies` avec sa version d'alors (`backup.rs`) ; le jeton d'accès JWT n'est pas révoqué (`middleware/auth.rs:81-195`, sans état : aucune lecture de la base) ; le frontend ne renouvelle qu'au `401` (`api-client.ts:234`, `refreshTokens`), et les jetons de renouvellement restaurés sont invalidés (manuel `sauvegarde-et-restauration.tex:874`). La fenêtre dure donc jusqu'à l'échéance du jeton d'accès : **15 minutes par défaut, réglable de 1 à 1440** (`KESH_JWT_EXPIRY_MINUTES`, `config.rs:739`). Effet relu au code : l'édition ouverte garde la version de l'onglet (plus haute que celle du serveur), chaque enregistrement rend un 409, la relecture est refusée (`adoptionDecision`, version inférieure) et le bloc repart avec la même version (`+page.svelte:343`, `emailVersion = r.version`) : « Conflit de version — les données ont été rechargées, réessayez » à chaque clic, jusqu'au rechargement. Aucune donnée perdue ni écrite. | **sort du code** : phrase au manuel (§ 6, décision de l'orchestrateur) |

Aucune des huit n'est déjà corrigée dans `main`.

## § 1 — #1011 et #997 : l'avis se lit et s'annonce champ par champ

**Correctif.** Un seul composant, `CompanyConflictNotice.svelte` (existant depuis la 34-6, aucun composant neuf), deux ajouts. *Pourquoi pas `FormField`* (`components/ui/form-field/form-field.svelte`, charte FO1, qui relie aide et erreur au champ) : y passer les dix champs de la société change leur mise en page (téléphone et site sans libellé visible, nom et IDE en ligne avec leurs boutons) et relève de la campagne de la charte, écran par écran ; ce lot garde le motif déjà employé dans Kesh, `aria-describedby={cond ? id : undefined}` (`OpenItemsScreen.svelte:538`, `VatReturnSettleDialog.svelte:217`, `AdminRestorePanel.svelte:347`). Le `Notice` de la charte (ME4, à créer) vise les bandeaux de page, non une ligne sous un champ.

1. **#997** : une fonction pure `conflictLineId(testid, field)` dans `company-conflict.ts` rend `<testid>-line-<slug>` (même kebab-case que les `data-testid` ; **sans le genre** « changed »/« merged », pour que la page n'ait pas à le connaître). La ligne d'un champ prend cet `id` ; chaque champ de `+page.svelte` (dix : `name`, `ideNumber`, `email`, `phone`, `website`, `street`, `building`, `postalCode`, `city`, `country`) porte `aria-describedby={describedBy(shownNameConflict, 'settings-company-name-conflict', 'name')}`, où `describedBy(notice, testid, field)` (pure, même fichier) rend `conflictLineId(testid, field)` **tant que la ligne est affichée** — c'est-à-dire d'après l'avis **visible** du § 2, le même que reçoit le composant —, `undefined` sinon. Aucun des dix champs ne porte aujourd'hui d'autre `aria-describedby` (relu : `grep -nF "aria-describedby" +page.svelte` vide) ; `Input` transmet `restProps` (`input.svelte:19`).
2. **#1011** : dans la région vive du bloc (`role="status"`), une liste `sr-only` qui nomme chaque champ en conflit ou repris avec sa valeur : « *Nom du champ* — enregistré entre-temps : *valeur* » / « *Nom du champ* — repris de l'enregistrement entre-temps : *valeur* ». Le composant reçoit une prop `labels: Record<string, string>` (le libellé traduit de chaque champ, que la page a déjà). **Deux clés neuves** par locale (quatre locales, `crates/kesh-i18n/locales/*/messages.ftl`), variables par le troisième argument d'`i18nMsg` (jamais `.replace()`, règle du composant) : `settings-company-conflict-changed-named`, `settings-company-conflict-merged-named`. La liste est `sr-only` : l'œil voit toujours les lignes sous les champs, le lecteur d'écran entend les valeurs nommées dans l'annonce du bloc ; rien n'est dit deux fois (les lignes sous les champs ne sont pas vives).

**Tests (rouges d'abord).**
- `CompanyConflictNotice.test.ts` (fichier neuf, avec `render` de `@testing-library/svelte`) : (a) région vive d'un bloc avec un champ en conflit et un champ repris : elle contient les deux libellés nommés et leurs valeurs ; sans le correctif, elle ne contient que les deux phrases génériques. (b) la ligne d'un champ porte l'`id` de `conflictLineId`, qu'elle soit « enregistré entre-temps » ou « repris ».
- `company-conflict.test.ts` : `conflictLineId` (kebab-case, `postalCode` → `postal-code`) ; `describedBy` (ligne affichée : l'`id` ; avis `null` ou champ absent de l'avis : `undefined`).
- `settings-page.test.ts` (bloc « conflit de version », `:610`) : après un 409 d'adresse, le champ `postalCode` en conflit a `aria-describedby` égal à l'`id` de sa ligne, et l'`id` existe dans le document ; sans conflit, aucun `aria-describedby` parasite. Un test de chaque autre bloc est inutile : la prop est posée par le même helper aux dix champs ; une **garde par lecture de source** (modèle des gardes de `frontend/src/lib/shared/`) vérifie que chaque `<CompanyConflictNotice … testid="t" field="x">` de la page a, dans la page, un appel `describedBy(…, 't', 'x')` (inventaire clos : dix sites, nombre épinglé ; une sonde positive — un site retiré d'une copie de la source fait rougir la garde — prouve qu'elle n'est pas vide par construction).
- `i18n-keys.test.ts` : `sitesTotal` recompté depuis la source, deux clés par locale vérifiées par le test de parité existant.

## § 2 — #991 : la ligne ne survit pas à la retouche du champ

**Règle (validation P1) : une ligne reste affichée tant qu'elle est vraie.** Les deux lignes ne disent pas la même chose :
- « *Repris de l'enregistrement entre-temps : X* » décrit **le champ** (il contient la valeur reprise). Elle devient fausse dès que le champ ne vaut plus `X` : elle disparaît.
- « *Enregistré entre-temps : X* » décrit **la valeur enregistrée** par l'autre, que le prochain enregistrement remplacera. Retoucher le champ vers une troisième valeur ne la rend pas fausse : le prochain envoi part avec la version relue (`emailVersion = r.version`, `+page.svelte:343`), sans nouveau 409, et **remplace toujours `X`**. Elle reste donc ; elle ne disparaît que si le champ vaut désormais `X` (l'administrateur a repris la valeur de l'autre : plus rien n'est remplacé). La masquer à la retouche ôterait l'avertissement « enregistrer de nouveau remplacera… » (manuel R126) au moment même où l'écrasement reste possible — ce que la 34-6 existe pour empêcher.

**Correctif.** Une fonction pure `visibleNotice(notice, current, normalizers)` dans `company-conflict.ts` : un champ de `merged` reste si `norm(current[f]) === norm(notice.stored[f])` ; un champ de `changed` reste si `norm(current[f]) !== norm(notice.stored[f])` ; `null` s'il ne reste rien. `norm` est celle du bloc (`normalizeCompanyValue` par défaut, `ADDRESS_NORMALIZERS`, `IDE_NORMALIZERS`), comme `companyEditConflict`. **Aucun champ neuf dans `CompanyConflictNoticeState`** : la comparaison se fait contre `notice.stored`, déjà là. La page dérive un avis visible par bloc (`let shownAddressConflict = $derived(visibleNotice(addressConflict, addressForm, ADDRESS_NORMALIZERS))`, etc. ; les valeurs courantes sont celles que lit déjà la garde de navigation, l. 782-796) et le passe à tous les `CompanyConflictNotice` du bloc (lignes et avis) et à `describedBy` (§ 1). Une ligne revient si le champ redevient vrai pour elle : c'est voulu.

**Ce que ça ne change pas** : le second envoi, ses règles et le 409 suivant (`companyEditConflict`, `sameBlockValues`, `adoptionDecision` intacts) ; seul l'affichage suit la saisie. L'avis de bloc « enregistrer de nouveau remplacera… » ne paraît que s'il reste une ligne « enregistré entre-temps » visible ; celui des champs repris, que s'il reste une ligne « repris » visible.

**Tests.** `company-conflict.test.ts` : `visibleNotice` (champ repris inchangé : gardé ; champ repris retouché : retiré ; champ en conflit retouché vers une troisième valeur : **gardé** ; champ en conflit ramené à la valeur enregistrée : retiré ; tous retirés : `null` ; normalisation : `Rue Test ` égale `Rue Test`, `ch` égale `CH` pour le pays, IDE écrit autrement égal). `settings-page.test.ts` : après un 409 d'adresse avec un champ repris (`city`) et un champ en conflit (`street`) : **taper** dans `city` fait disparaître sa ligne « Repris… » (sans le correctif elle reste : rouge pour la bonne raison) ; la rétablir la fait revenir ; taper une autre valeur dans `street` **garde** sa ligne et l'avis de bloc ; y taper la valeur enregistrée la retire, et l'avis « remplacera » avec elle.

## § 3 — #1014 : la liste des comptes bancaires suit sa propre séquence

**Correctif.** Les comptes bancaires ne dépendent pas de la version de la société : ils ont leur propre séquence, `bankSeq` (0 au chargement). Un helper `adoptBankAccounts(full, seq)` dans `+page.svelte` : si `data` et `seq >= bankSeq`, `data = { ...data, bankAccounts: full.bankAccounts }` et `bankSeq = seq`. **Un seul chemin** : `reloadAfterConflict` l'appelle toujours, juste après `adoptCompany(fresh.company, seq)`, que la société soit adoptée ou non ; `adoptCompany` perd son paramètre `full` (seul appelant qui le passait : `:155`) et ne fait plus que `data = { ...data, company }` (sa doc-comment `@param full` se retire). Ainsi une relecture refusée pour sa version met quand même la liste à jour, et une relecture plus ancienne que des comptes plus frais ne les écrase pas. Aucune autre requête de la page ne rend de comptes bancaires (`grep -nF "bankAccounts" +page.svelte` : l. 1280-1281 seulement) ; le chargement (`:756`) les pose avec `bankSeq = 0`.

**Test.** `settings-page.test.ts` : chargement avec le compte A ; 409 sur l'adresse, relecture différée (promesse tenue) ; un succès d'un autre bloc (version 10) passe avant ; la relecture rend la version 9 avec les comptes A et B ; on attend la liste : **B affiché**. Sans le correctif, la liste garde A. Test réciproque : une relecture plus ancienne (seq inférieure) ne remplace pas une liste plus fraîche.

## § 4 — #1129 : la borne du verrou se recalcule à l'usage

**Correctif.** `maxLockDate` devient un `$state` initialisé comme aujourd'hui, et se **recalcule à l'entrée dans chacun des deux champs de date** (`onfocus`, que `Input` transmet par `restProps`, l. 1356 et 1379). Motif déjà employé : `freezeToday` du gel de compte (`accounts/+page.svelte:669-681`, relu à l'ouverture du dialogue). **Pas de recalcul à l'envoi** : `submitLock`/`submitUnlock` ne comparent pas la date à `max`, et les champs ne sont pas dans un `<form>` (aucune validation native à l'envoi) ; recalculer là ne changerait rien. Pas de minuterie. Le serveur reste l'autorité (`booksLockBoundNotPast`, `crates/kesh-db/src/repositories/companies.rs:1217` et `:1306`) : aucune course possible sur les livres, l'écran ne fait que proposer. **Angle mort assumé** : un champ qui garde le focus de 23 h 59 à minuit passé, puis dont on ouvre le calendrier sans en sortir, garde la borne de la veille (plus restrictif, jamais plus permissif ; recharger ou sortir du champ suffit).

**Test.** `settings-page.test.ts`, bloc « borne du verrou la nuit » (`:336`, `pinTimeZone('Europe/Zurich')`, temps simulé) : la page s'ouvre le 10 mars à 23 h 50 (borne : 9 mars) ; le temps avance à 00 h 30 le 11 ; `focus` sur le champ : `max` vaut le 10 mars. Sans le correctif, il garde le 9.

## § 5 — #804 : l'écran MCP distingue l'enregistré de ce qui est coché

**Correctif.** Quand `actif !== lus.enabled`, une seconde ligne, **sous** la phrase d'état enregistré (qui ne change pas), dit « Modification non enregistrée : le serveur sera activé à l'enregistrement. » / « … désactivé … » (`data-testid="mcp-server-state-pending"`, `role="status"` posé dès l'ouverture, vide, comme l'avis de la société). Deux clés neuves par locale (`mcp-server-state-pending-on`, `mcp-server-state-pending-off`). La ligne disparaît à l'enregistrement (`remplir` met `lus` à jour) et si l'on décoche de nouveau.

**Tests.** `McpSettingsSection.test.ts` : serveur désactivé, on coche : la ligne « sera activé » paraît **et** la phrase « Désactivé : … » reste (c'est l'état réel) ; on décoche : elle disparaît ; on enregistre (réponse `enabled: true`) : la phrase d'état passe à « Activé : … » et la ligne disparaît. Sans le correctif, rien ne paraît au cochage. Cas inverse (serveur activé, on décoche) : « sera désactivé ».

## § 6 — #1013 et #1001 : écrits, non codés (décision de l'orchestrateur, à confirmer par Guy)

**Décision de l'orchestrateur du 2026-12-19, en application de la règle de Guy du 2026-12-04 (« les cas rares s'écrivent, ils ne se codent pas ») : #1013 et #1001 s'écrivent au manuel en une phrase chacune, sans code.** Ni l'un ni l'autre ne fausse les comptes ni les données. Guy peut la défaire ; à défaut, elle vaut.

- **#1013** : l'écran peut continuer d'afficher l'ancien état du verrou (« Aucun verrou » ou la borne précédente) après la pose d'une borne, si trois requêtes de la même page sont en vol à la fois (un bloc de la société enregistré, sa relecture après un refus, le verrou) et reviennent dans un ordre précis ; l'effet dure jusqu'au rechargement et ne touche ni les livres ni les données (le verrou ne porte aucune version). Le coder rouvre la règle `adoptionDecision`, que quatre passes de revue de la 34-6 ont réglée (le `Math.max` est un choix de la P4) : risque de recyclage pour un cas qui ne fausse rien. **Angle mort assumé.** *Variante simple, si Guy demande du code* : après un succès de verrou ou de levée dont `adoptCompany` rend `false`, relire la société (`fetchCompanyCurrent`) avec une séquence neuve, sans toucher la règle pure ; test : le scénario de l'issue.
  Phrase du manuel, là où l'on voit le symptôme (`ecritures-comptables.tex`, § *Arrêter les livres à une date : le verrou de période*, `sec:verrou-periode`, après la phrase de la veille, l. 707-709) : *« Si vous verrouillez pendant qu'une modification de la société est relue après un refus, l'écran peut continuer d'afficher l'ancien verrou ; la borne est pourtant posée : rechargez la page pour la voir. »*
- **#1001** : phrase du manuel, au chapitre de la société (`facturation.tex`, `sec:conflit-societe`, un `\item` de la liste `\keshregles`), **sans parler de version** (notion que l'utilisateur ne voit pas) : *« Après la restauration d'une sauvegarde, un onglet resté ouvert sur \emph{Paramètres} peut refuser chaque enregistrement de la société comme modifiée entre-temps : rechargez la page. »* Elle renvoie à `sauvegarde-et-restauration.tex:874` (les sessions prennent fin au plus tard à l'échéance du jeton d'accès) par un `\S\ref`, sans répéter la règle ni nommer de durée (15 minutes par défaut, mais réglable : `KESH_JWT_EXPIRY_MINUTES`, 1 à 1440).
- Ces deux issues se ferment à la release avec la preuve (phrase au manuel, ligne citée), sauf si Guy défait la décision ; #1013 entre alors au lot par la variante simple.

## Critères d'acceptation

1. **AC-1 (#1011)** : la région vive d'un bloc de la société en conflit contient chaque champ nommé avec sa valeur, dans les quatre locales.
2. **AC-2 (#997)** : chaque champ de la société qui a une ligne d'avis la désigne par `aria-describedby`, tant qu'elle est affichée.
3. **AC-3 (#991)** : une ligne d'avis reste affichée tant qu'elle est vraie : « Repris… » disparaît quand le champ ne vaut plus la valeur reprise ; « Enregistré entre-temps… » reste quand le champ est retouché, et disparaît quand il vaut la valeur enregistrée ; l'avis de bloc suit les lignes qui restent ; une ligne revient quand elle redevient vraie ; aucun envoi ne change.
4. **AC-4 (#1014)** : une relecture refusée pour sa version met à jour la liste des comptes bancaires ; une relecture plus ancienne ne l'écrase pas.
5. **AC-5 (#1129)** : la borne `max` du verrou et du déverrouillage est la veille du jour de Zurich **au moment** où l'on entre dans le champ.
6. **AC-6 (#804)** : cocher ou décocher « Serveur activé » affiche une ligne « sera activé / désactivé à l'enregistrement » ; la phrase d'état enregistré ne change qu'à l'enregistrement.
7. **AC-7 (#1013, #1001)** : les phrases du § 6 sont au manuel ; #1013 est déclaré angle mort assumé (ou traité par la variante simple si Guy le décide).
8. **AC-8** : aucune règle de `companyEditConflict`, de `sameBlockValues` ni d'`adoptionDecision` ne change (sauf variante simple de #1013, qui n'y touche pas non plus).
9. **AC-9 (manuel)** : chaque règle visible nouvelle est écrite une fois (§ Manuel).

## Tâches (tests rouges d'abord)

- [ ] **T0** — Étape 0 du dev : relire les lignes citées de la tête de la branche (les numéros dérivent) ; confirmer que `Input` transmet `onfocus` et `aria-describedby` (`restProps`).
- [ ] **T1** — Tests rouges : § 1 (`CompanyConflictNotice.test.ts`, `company-conflict.test.ts`, page, garde par source), § 2, § 3, § 4, § 5. Les voir échouer pour la bonne raison avant d'écrire le correctif ; consigner chaque échec au Dev Agent Record.
- [ ] **T2** — Correctifs : `company-conflict.ts` (`conflictLineId`, `describedBy`, `visibleNotice` ; l'état d'avis ne change pas), `CompanyConflictNotice.svelte`, `+page.svelte` (cinq avis visibles dérivés, dix `aria-describedby`, `adoptBankAccounts`/`bankSeq` et `adoptCompany` sans `full`, `maxLockDate` au focus), `McpSettingsSection.svelte`.
- [ ] **T3** — i18n : quatre clés par locale (deux § 1, deux § 5), ordre et ton des fichiers existants, `sitesTotal` recompté, `npm run lint-i18n-ownership`.
- [ ] **T4** — Manuel (§ Manuel) et Notes de version.
- [ ] **T5** — Recette visuelle (§ ci-dessous).
- [ ] **T6** — Gate et E2E (§ Gate) ; une revue de la story par le protocole complet (premier passage jamais ciblé).

## Recette visuelle

Base de **démonstration jetable** (jamais celle du NAS, `~/kesh/` en lecture seule), thème clair, captures dans `kesh-gate-logs/e110/110-7/` (hors dépôt), jointes au Dev Agent Record et au prompt de revue :

1. Société, adresse après un 409 : lignes « Enregistré entre-temps » et « Repris… » sous les champs, avis de bloc ; puis après avoir retouché le champ repris (sa ligne a disparu) ; puis après l'avoir rétabli (elle revient) ; puis après avoir retouché le champ en conflit vers une autre valeur (sa ligne et l'avis « remplacera » restent).
2. Société, deux états de l'avis de bloc : avec un champ en conflit, avec un champ seulement repris.
3. Serveur MCP : désactivé, case décochée ; case cochée non enregistrée (phrase « Désactivé » **et** ligne « sera activé ») ; après enregistrement (« Activé »).
4. Le verrou des livres : l'écran ne change pas d'aspect ; la capture est celle du champ ouvert (borne lue dans l'outil de développement, indiquée en légende).
5. Le contenu de la région vive (`sr-only`) ne se photographie pas : il se prouve par le test (a) du § 1 ; une capture de l'arbre d'accessibilité du navigateur le complète si disponible.

## Manuel

Une règle s'écrit une fois ; ailleurs on renvoie (décision de Guy du 2026-12-15).

- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, § *Une modification de la société faite entre-temps* (`sec:conflit-societe`, l. 450-469 ; chapitre réécrit : des `\item` de la liste `\keshregles`, numérotés `% Rnnn` à la suite de la dernière règle du chapitre, recomptée à l'intégration — `grep -o '% R[0-9]*' facturation.tex | grep -o '[0-9]*' | sort -n | tail -1` —, sans renuméroter R123-R130) : (i) la mention « Repris… » disparaît quand vous modifiez le champ, et revient si vous lui rendez la valeur reprise ; la valeur « Enregistré entre-temps » reste affichée tant que le champ ne la porte pas, puisqu'enregistrer la remplacera (complète R124-R127 sans les recopier) ; (ii) un lecteur d'écran entend, avec l'avis du bloc, chaque champ nommé et sa valeur, et chaque champ annonce sa ligne ; (iii) la phrase de #1001 (§ 6). Les chapitres `comptes-bancaires.tex:207`, `carnet-d-adresses.tex:77` et `comptabilite-analytique.tex:49` renvoient à cette section : **ne pas les modifier**, mais la règle (i) dit qu'elle ne vaut que pour la société (ces écrans n'ont pas changé).
- `docs/manual/fr/chapitres/administration/le-serveur-mcp.tex:46` (description de l'écran *Serveur MCP*) : une phrase — sous la case, le texte dit l'état **enregistré** ; tant que la case cochée diffère de lui, une seconde ligne dit « Modification non enregistrée : le serveur sera activé (désactivé) à l'enregistrement. ». **Ne pas toucher l. 299** : c'est le parcours *joué* le 27 octobre 2026, dont chaque geste dit s'il a été observé ; y ajouter la ligne prétendrait l'avoir observée. Sa phrase « Ce n'est qu'après l'enregistrement que le texte sous la case passe… » reste vraie.
- Le verrou des livres : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, `sec:verrou-periode`, l. 707-709 (« l'écran propose cette veille --- la veille du jour de Zurich, quel que soit le fuseau de votre poste. ») : compléter par « relevée quand vous entrez dans le champ », puis la phrase de #1013 (§ 6). Le renvoi d'administration (`mise-a-jour-de-kesh.tex:356`, « borne du verrou de période ») ne change pas.
- Les quatre manuels sont tenus par les gardes de cohérence : DE, IT et EN suivent la politique en vigueur (traductions plus tard). PDF régénérés à la release, jamais commités ici.

## Gate

Frontend, depuis `/home/gcorbaz/devel/kesh-e110/frontend` (via `scripts/mem-guard.sh`, verrou de gate) :
- `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` ;
- E2E des specs touchées : `company-name.spec.ts`, `company-address.spec.ts`, `company-contact-details.spec.ts`, `company-ide.spec.ts`, `company-name-header.spec.ts`, `mcp-server.spec.ts` (la phrase d'état) ; si un spec dépend du texte « Désactivé » sous la case, l'adapter dans la story ;
- **gate complet à la clôture de la story, et avant tout push**, même sans Rust : les catalogues `crates/kesh-i18n/locales/*/messages.ftl` sont lus par les tests Rust (`crates/kesh-i18n/src/loader.rs:48`, tests de `kesh-api`), et les chapitres du manuel par `crates/kesh-api/tests/textes_coherents.rs` (G29 et suivantes) ; le fichier d'epic l'impose (« Gate complet et E2E complet à la clôture de chaque story ») ; base remise à zéro avant. Entre deux passes de revue : gate ciblé frontend + `cargo nextest run -E 'binary(textes_coherents)'` si le manuel a bougé. E2E complet à la clôture de la story. Un rouge s'écarte contre `docs/testing.md` § *Les échecs attendus*, rejoué sur `main` avant d'être classé.

## Notes de version (assemblées à la release)

Corrigé — Société : l'avis d'un conflit de version est lu par le lecteur d'écran avec le nom de chaque champ et ses valeurs, relié au champ ; la mention « Repris… » disparaît quand on retouche le champ, la valeur enregistrée par l'autre reste affichée tant qu'enregistrer la remplacera. La liste des comptes bancaires reste à jour après une relecture. La borne du verrou des livres suit la date du jour. Serveur MCP : une case cochée mais non enregistrée est signalée sous la case. Manuel : deux cas rares écrits (restauration avec onglet ouvert ; enregistrement et verrouillage simultanés). Aucune migration.

## Décisions et questions

**D1 (décision de l'orchestrateur du 2026-12-19, à confirmer par Guy). #1013 et #1001 s'écrivent au manuel, sans code** (§ 6), par la règle du 2026-12-04 : ni l'un ni l'autre ne fausse les comptes ni les données. #1001 dure jusqu'à l'échéance du jeton d'accès après une restauration (15 minutes par défaut, réglable jusqu'à 24 h), avec un onglet resté ouvert ; #1013 demande trois requêtes en vol dans un ordre précis. Si Guy veut #1013 en code, la variante simple est au § 6 (relire après un verrou), sans toucher à `adoptionDecision`.

**Q2 (réglée : la fiche suit la recommandation). #804 : le libellé.** « Modification non enregistrée : le serveur sera activé / désactivé à l'enregistrement », en ligne séparée sous l'état enregistré, plutôt que de réécrire la phrase d'état (forme de l'issue : « Désactivé — sera activé à l'enregistrement »). Guy peut encore préférer la forme de l'issue ; rien d'autre n'en dépend.

Aucune question ouverte ne bloque le développement.

## Dev Agent Record

*(vide : à remplir au développement)*

## Change Log

- 2026-12-19 — Fiche rédigée (Sonnet 5.5) : huit issues relues au code, six retenues (#1011, #997, #991, #1014, #1129, #804), deux écrites au manuel au lieu de code (#1013, #1001) ; aucune déjà corrigée ; deux questions pour Guy.
- 2026-12-19 — Validation P1 (Opus 5.5, complète, contexte frais ; rapport `kesh-gate-logs/e110/110-7-validate-p1.md`). **3 MEDIUM, 8 LOW, 0 HIGH, 0 CRITICAL** (11 findings). MEDIUM : M1 (#991) masquer « Enregistré entre-temps » à la retouche ôtait l'avertissement alors que le prochain envoi remplace toujours la valeur de l'autre → règle « une ligne reste tant qu'elle est vraie », comparée à `notice.stored`, sans champ `input` neuf ; M2 « gate complet seulement si du Rust change » contraire au CLAUDE.md et à l'epic, et les FTL et le manuel sont lus par des tests Rust → gate complet à la clôture ; M3 la ligne MCP prescrite dans le parcours *joué* (`le-serveur-mcp.tex:299`) → l. 46. LOW : `describedBy` sans `testid` et `id` dépendant du genre ; recalcul de `maxLockDate` à l'envoi inutile (motif `freezeToday`), angle mort écrit ; `adoptBankAccounts` en un seul chemin, `full` retiré ; #1001 « au plus 15 minutes » faux (`KESH_JWT_EXPIRY_MINUTES` 1-1440) et phrase du manuel sans « version » ; phrase de #1013 inexacte (« tarder ») et placée au verrou ; chapitre du verrou localisé (`ecritures-comptables.tex:707-709`) et numérotation `% Rnnn` ; numéros de ligne dérivés ; justification de `CompanyConflictNotice` (existant) contre `FormField`/`Notice`. Q1 retirée, écrite en D1 (décision de l'orchestrateur, à confirmer par Guy) ; Q2 réglée sur la recommandation. Statut laissé `drafted` ; une passe de plus est due (MEDIUM corrigés).
