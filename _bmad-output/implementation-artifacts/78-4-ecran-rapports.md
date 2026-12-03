# Story 78-4-ecran-rapports : huit défauts de l'écran des rapports, un seul fichier (#1711, #1715, #1716, #1717, #1719, #1721, #1723, #1726)

Status: drafted

## Story

En tant que **comptable qui consulte les rapports**,
je veux que **l'écran des rapports n'envoie pas une période incohérente au serveur, n'affiche pas l'erreur d'un export au-dessus d'un autre rapport, garde l'ancien rapport grisé pendant un rechargement et n'empile pas d'entrées d'historique inutiles**,
afin que ce que je vois, ce que j'exporte et ce que le bouton *Retour* me rend soient toujours d'accord.

- Issues : [#1711](https://github.com/guycorbaz/kesh/issues/1711) (**P3**), [#1715](https://github.com/guycorbaz/kesh/issues/1715) (**P3**), [#1716](https://github.com/guycorbaz/kesh/issues/1716), [#1717](https://github.com/guycorbaz/kesh/issues/1717), [#1719](https://github.com/guycorbaz/kesh/issues/1719), [#1721](https://github.com/guycorbaz/kesh/issues/1721), [#1723](https://github.com/guycorbaz/kesh/issues/1723), [#1726](https://github.com/guycorbaz/kesh/issues/1726) (**P4**). **Epic 78**, release visée v0.23.1.
- **Aucune migration, aucun changement d'API.** Aucun effet sur les comptes : c'est de l'affichage et de la navigation. Release `c`.
- Modules touchés : frontend seul, `frontend/src/routes/(app)/reports/+page.svelte` (tout le code), `reports-page*.test.ts` (tests), un test E2E, `docs/manual/fr/user-manual.tex`, quatre catalogues i18n.
- **Regroupement de huit issues dans une story** : entorse à « une issue par fiche » (règle du 2026-12-01), voulue par l'epic (même fichier, défauts ponctuels décrits ligne par ligne dans chaque issue). **Si une des huit résiste (D5, #1716, #1723), elle sort** et la story se clôt sans elle ; le plan de repli de l'epic (« ne garder que #1711 et #1726 ») reste ouvert au Project Lead.

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Les huit défauts existent encore. **Les numéros de ligne cités par les issues ont dérivé** (le fichier fait 1843 lignes) : les lignes ci-dessous sont celles de la v0.23.0, relues le 2026-12-03 ; **le développeur les repère par le nom de la fonction**.

| Issue | Code défectueux (`+page.svelte`) |
|---|---|
| #1711 | `ledgerQuery()` (l. 566-574) ne contrôle que `!ledgerFrom \|\| !ledgerTo` ; `generateLedger()` (l. 1433) lance `generate()` sans contrôle ; le bouton `ledger-generate` n'est grisé que par `!ledgerFrom \|\| !ledgerTo` (l. 1612) ; la branche grand livre d'`applyUrl()` (l. 1218-1223) pose les champs puis `ledgerPeriodInvalid = false` et `loadActiveIfNeeded()`. `parseReportUrl` (`reports-url.ts` l. 113) ne compare pas `from` et `to`. `ledgerPeriodValid()` (l. 1444) existe et n'est branchée que sur `ledgerLoadsItself()`. |
| #1715 | `resyncActiveGroupedTab()` (l. 417-424) : la garde est `displayed && !loading && inFlightTab !== activeTab && …` ; elle ne regarde pas `refreshing` d'**un autre** onglet. `generate()` appelle `invalidateInFlight()` (l. 300-309), qui remet `refreshing = false` : le rechargement grisé de l'autre onglet est jeté. |
| #1716 | Le lien « Rapports » du menu est un `<a href="/reports">` (`+layout.svelte` l. 107, rendu l. 446) : un clic empile l'adresse `/reports` ; la page la normalise ensuite par `writeUrl(canonical, true)` (remplacement de cette seule nouvelle entrée) : l'historique porte deux entrées identiques. |
| #1717 | `exportReport` (l. 1001 : branche grand livre l. 1017-1022, branche projet l. 1056-1062, branche classique l. 1094-1099) et `exportAgedCsv` (l. 1119-1135) posent `errorMsg` après un `await`, **sans contrôler l'onglet** ; les onglets ne sont pas désactivés pendant un export. Modèle à copier : `failureIfCurrent(mySeq, myTab, e)` (l. 318-320). |
| #1719 | `generate()` : les branches grand livre (l. 691), balance âgée (l. 719) et projet (l. 745) posent `loading = true` ; seule la branche classique honore `keepDisplay` (l. 789-790, `refreshing = true`). Le gabarit (l. 1795-1806) cache le rapport quand `loading && inFlightTab === activeTab` et le grise quand `reloadingActive`. Le manuel dit déjà : « pendant un rechargement, le rapport précédent reste à l'écran, grisé » (l. 4611-4612). |
| #1721 | `selectTab()` (l. 1344) appelle `updatePeriodInvalid()` (l. 1375), qui ne recalcule que `periodInvalid` des onglets classiques, **pas** `ledgerPeriodInvalid` (l. 152) ; seul `commitLedger()` (l. 1480) le recalcule. Filtré sur un compte avec une date vide ou invalide, `ledgerLoadsItself()` est faux (l. 1452) : rien ne se charge, *Générer* n'est pas proposé (l. 1608 : seulement sans compte), et le gabarit ne dit rien (l. 1827 : l'instruction « Choisissez une période… »). |
| #1723 | `urlForTab()` (l. 624-646) : quand `champsEnVol` est vrai (`inFlightTab === tab && inFlightKey === key`), elle rend `key`, la clé de la demande **en vol**, et non la clé affichée (`shown`). Un clic sur l'onglet A **depuis l'onglet B**, alors que la redemande de A est encore en vol (B groupé, mémoire, n'a rien relancé), inscrit cette clé ; si la redemande échoue, l'entrée désigne une vue jamais affichée. *Le scénario n'est pas rejoué par l'issue : il se reproduit d'abord (tâche 1).* `selectTab(next)` sort aussitôt quand `next` est déjà actif (l. 1345) : le clic sur l'onglet déjà actif n'est pas le chemin. |
| #1726 | Le bouton `aged-report-export-csv` (l. 1738) : `disabled={exporting \|\| agedReceivables === null}` ; les trois autres exports portent `activeBusy` (l. 1623, 1632, 1708, 1717). |

## Décisions

- **D1 — #1711 : une seule source de vérité, `ledgerPeriodValid()`.** `ledgerQuery()` rend `null` quand la période n'est pas demandable (dates complètes **et** début au plus tard à la fin) : `generate()`, `fieldsKey('general-ledger')` et `loadActiveIfNeeded()` le respectent par construction (`if (!base) return`). `generateLedger()` sort aussi aussitôt (défense en profondeur, un test par chemin, comme l'issue le demande). Le bouton `ledger-generate` se grise sous `!ledgerPeriodValid()`. `applyUrl()` pose `ledgerPeriodInvalid = !ledgerPeriodValid()` (et non `false`) après avoir posé les champs : le message `report-period-invalid` paraît sous les dates, **rien n'est demandé au serveur**. Le menu d'exercice se remet d'accord par `syncLedgerMenu()` (déjà appelé).
- **D2 — #1721 : le drapeau se recalcule à l'entrée sur l'onglet, une invite dit pourquoi rien ne charge.** `selectTab()` et l'entrée par adresse recalculent `ledgerPeriodInvalid` pour le grand livre (`estDateStockable(from) && estDateStockable(to) && from > to`, comme `commitLedger`), à côté de `updatePeriodInvalid()` ; extraire une petite fonction commune plutôt que copier la ligne (DRY, `commitLedger` l'emploie aussi). **Invite** : quand un compte est choisi, que la période n'est pas demandable et qu'**aucun** message de période invalide n'est affiché, le gabarit montre une ligne `ledger-period-incomplete` (nouvelle clé `reports-ledger-period-incomplete`, quatre locales) : « Complétez les deux dates pour afficher le grand livre de ce compte. » Avec `from > to`, c'est le message existant qui parle, pas l'invite (jamais les deux). Sans compte, rien ne change (*Générer* reste le geste).
- **D3 — #1719 : `refreshing` quand un rapport est déjà affiché**, pour le grand livre filtré, la balance âgée et les deux rapports par compte analytique. Chaque branche de `generate()` pose `refreshing = true` si **son** rapport est affiché (`generalLedger !== null`, `agedReceivables !== null`, `projectExpenses`/`projectReturn !== null`), `loading = true` sinon ; `options.keepDisplay` (déjà documenté) s'honore pour tous. ⚠️ **Le `finally` de ces trois branches ne rabaisse aujourd'hui que `loading`** : il rabaisse aussi `refreshing` (sinon le rapport reste grisé à vie, test dédié). `activeBusy` et `reloadingActive` couvrent déjà les deux drapeaux. Un échec garde l'ancien rapport (comme les rapports classiques, qui gardent l'affichage) : c'est le comportement de la branche classique, repris sans décision nouvelle.
- **D4 — #1715 : la garde regarde les deux drapeaux.** `resyncActiveGroupedTab()` : `!loading && !refreshing` ; `inFlightTab !== activeTab` reste (une demande de **cet** onglet est aussi exclue). La fin de la demande en vol appelle `afterGeneration` qui rattrape l'onglet. **À rapprocher de #1641** (changement de vue du bilan, voisine) : le développeur la lit pour ne pas rouvrir le même chemin ; elle n'entre pas dans la story.
- **D5 — #1716 : l'arrêt se joue dans la page, par `beforeNavigate`, sans toucher au menu.** Une navigation de type `link` vers `/reports` sans paramètre, **quand la page affiche déjà l'adresse canonique que cette navigation normaliserait**, est annulée (`cancel()`) : aucune entrée n'est empilée. Quand un autre rapport est affiché (le grand livre, par exemple), le clic reste ce qu'il est : il ouvre le Bilan, et *Retour* ramène au rapport quitté. **Pourquoi pas `data-sveltekit-replacestate` au menu** : il remplacerait aussi l'entrée du grand livre, et *Retour* ne la rendrait plus. La clé canonique de l'adresse vide se calcule par le même chemin que `applyUrl` (onglet par défaut, exercice par défaut) : le développeur en fait une **fonction pure** sans effet de bord ; **s'il n'y parvient pas sans dupliquer la règle, #1716 sort de la story** et reste ouverte, avec la raison au Dev Agent Record.
- **D6 — #1717 : l'erreur d'un export ne paraît que si l'onglet de départ est encore actif.** Chaque export mémorise `const myTab = activeTab` avant son premier `await` et n'écrit `errorMsg` que si `activeTab === myTab` (même règle que `failureIfCurrent`). Les quatre sites : grand livre, projet, classique, balance âgée. **Un helper `exportFailureIfCurrent(myTab, e)`** porte les deux branches (`isApiError` avec code, repli `reports-export-error-generic`) et remplace les quatre copies du même bloc (DRY). Un export qui **réussit** n'est pas concerné (le fichier est déjà téléchargé).
- **D7 — #1723 : l'adresse écrite au clic est celle du rapport affiché.** Dans `urlForTab()`, pour un rapport groupé dont l'onglet affiche le même rapport (`reportPart` égaux), la clé **affichée** est rendue même quand la demande en vol est celle des champs ; la réponse acceptée écrit ensuite sa clé (`writeUrlAtResponse`, qui **remplace** l'entrée). **Le développeur relit d'abord le motif de la condition `!champsEnVol` (story 55-1b, D4 : « la présentation n'entre dans l'URL que par la réponse »)** et le cite au Dev Agent Record : si la règle 55-1b exige cette condition, #1723 sort de la story avec la preuve. La reproduction (tâche 1) précède toute modification.
- **D8 — #1726 : `activeBusy` s'ajoute à la condition du bouton CSV de la balance âgée**, comme aux autres exports. Rien d'autre.

## Critères d'acceptation

1. **AC-1 (#1711)** — Adresse du grand livre dont `from` > `to` : aucune demande part (`getGeneralLedger` jamais appelé), le message `report-period-invalid` paraît sous les dates, *Générer* (tous les comptes) est grisé ; *Générer* ne lance rien même si la fonction est appelée (`generateLedger` gardée). Corriger une date rétablit le bouton et, filtré, le chargement.
2. **AC-2 (#1715)** — Pendant le rechargement grisé d'un onglet (`refreshing`), un clic sur un onglet groupé désaccordé **ne lance aucune demande** : le rechargement en cours va à son terme ; à sa fin, l'onglet actif est remis d'accord.
3. **AC-3 (#1716)** — Le Bilan affiché sous son adresse canonique, un clic sur *Rapports* du menu n'ajoute **aucune** entrée d'historique : `history.length` ne change pas, le premier *Retour* quitte la page. Un autre rapport affiché : le clic ouvre le Bilan **avec** une entrée ; *Retour* ramène à ce rapport.
4. **AC-4 (#1717)** — L'échec d'un export, quel que soit l'onglet de départ (grand livre, projet, classique, balance âgée), n'affiche aucun message si l'utilisateur est passé sur un autre onglet avant l'échec ; il l'affiche s'il y est resté.
5. **AC-5 (#1719)** — Au rechargement du grand livre filtré, de la balance âgée et d'un rapport par compte analytique, l'ancien rapport reste affiché, grisé (`opacity-60`), sans « Chargement… » ; `aria-busy` est vrai ; **à la réponse (réussie ou en échec), plus rien n'est grisé** (`refreshing` rabaissé). Le premier chargement (aucun rapport affiché) garde « Chargement… ».
6. **AC-6 (#1721)** — Au retour sur l'onglet du grand livre, le message de période invalide est recalculé d'après les dates conservées. Compte choisi et période incomplète : l'invite `ledger-period-incomplete` paraît ; compte choisi et début après fin : le message de période invalide seul ; aucun compte : ni l'un ni l'autre n'est ajouté.
7. **AC-7 (#1723)** — Reproduit par le scénario de D7 : l'entrée d'historique écrite au clic désigne le rapport affiché, non la demande en vol ; si la redemande échoue, elle ne désigne pas une vue jamais affichée.
8. **AC-8 (#1726)** — Pendant un rechargement de la balance âgée, le bouton `aged-report-export-csv` est grisé ; il se rouvre à la réponse.
9. **AC-9 (non-régression)** — Les tests existants des pages de rapports passent sans assouplissement (`reports-page.test.ts`, `reports-page-55-2.test.ts`, `reports-page-groupes.test.ts`, `reports-page-url.test.ts`), sauf ceux qui **décrivaient le défaut** ; chacun est nommé au Dev Agent Record, avec son motif.
10. **AC-10 (textes)** — La clé `reports-ledger-period-incomplete` existe dans les quatre catalogues ; les gardes i18n passent ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` est **recompté** (voir « Catalogues i18n »).
11. **AC-11 (manuel)** — voir « Manuel ».

## Tests à écrire, en rouge d'abord

Chaque test est **vu rouge sur `origin/main`** (sonde positive : il tombe sur l'ancien code, pour la bonne raison, avant le correctif). Les fixtures existantes de `reports-page-55-2.test.ts` (grand livre), `reports-page-groupes.test.ts` (onglets groupés, `refreshing`), `reports-page.test.ts` et l'assistant d'URL `page-url.test-helper.svelte.ts` se réemploient.

1. **#1711** (`reports-page-55-2.test.ts`) — `adresse du grand livre début après fin : rien n'est demandé` (`getGeneralLedger` jamais appelé, `report-period-invalid` visible, `ledger-generate` désactivé) ; `generateLedger ne lance rien période invalide` (clic **forcé** sur le bouton ; le test prouve que le grisé n'est pas la seule garde en appelant le gestionnaire par une période rendue invalide après le rendu) ; **sonde positive** : une adresse valide charge.
2. **#1715** (`reports-page-groupes.test.ts`) — `un clic sur un onglet groupé désaccordé n'interrompt pas le rechargement d'un autre onglet` : onglet A en `refreshing` (promesse en attente), vue de B désaccordée, clic sur B : le nombre d'appels API n'augmente pas ; la promesse de A résolue, B est remis d'accord (un appel).
3. **#1716** (`reports-page-url.test.ts` pour la fonction pure et l'annulation ; **E2E** pour l'historique réel, voir plus bas) — `beforeNavigate` annule la navigation vers `/reports` quand l'adresse canonique est déjà affichée ; ne l'annule pas pour un autre rapport affiché.
4. **#1717** (`reports-page.test.ts`) — `l'échec d'un export ne s'affiche pas sur un autre onglet`, **quatre cas** (grand livre, projet, classique, balance âgée) : l'export en attente, `selectTab` vers un autre onglet, rejet : `role="alert"` absent ; **sonde positive** : même scénario sans changement d'onglet, le message paraît.
5. **#1719** (`reports-page-55-2.test.ts`, `reports-page.test.ts`) — `le rechargement du grand livre filtré garde l'ancien rapport grisé` ; idem balance âgée et rapport par compte analytique : `report-loading` absent, `report-content` porte `opacity-60`, `aria-busy="true"`, **puis**, la réponse reçue, ni grisé ni `aria-busy` ; **un cas d'échec** : la réponse rejetée, plus rien n'est grisé et l'ancien rapport reste (le piège du `finally`, D3) ; sonde positive : le premier chargement montre « Chargement… ».
6. **#1721** (`reports-page-55-2.test.ts`) — `retour sur le grand livre : le message de période invalide est recalculé` ; `compte choisi, période incomplète : l'invite paraît` ; `début après fin : le message seul, pas l'invite` ; `sans compte : pas d'invite`.
7. **#1723** (`reports-page-groupes.test.ts`) — le scénario de D7 (A en redemande, clic sur B puis sur A, redemande de A rejetée) : l'adresse écrite au second clic est la clé affichée de A.
8. **#1726** (`reports-page.test.ts`) — `l'export CSV de la balance âgée est grisé pendant un rechargement` ; rouvert à la réponse.
9. **E2E ciblé** (`frontend/tests/e2e/reports-navigation.spec.ts`, un test de plus) — #1716 : ouvrir `/reports`, relever `history.length`, cliquer *Rapports* du menu, `history.length` inchangé ; puis ouvrir le grand livre, cliquer *Rapports* : le Bilan s'affiche et *Retour* ramène au grand livre. Les tests Vitest ne rejouent pas fidèlement l'historique du navigateur : c'est ce test qui le prouve. L'E2E complet passe à la clôture (`e35-dev-commun.md`).

## Mutations à jouer

Chacune est **restaurée, le fichier touché** (`touch`), puis le diff relu (`git diff --stat` vide hors fichiers de la story).

- **M1** — `ledgerQuery()` ne contrôle plus `ledgerPeriodValid()` → le test 1 rougit.
- **M2** — `applyUrl` remet `ledgerPeriodInvalid = false` → le message ne paraît plus : le test 1 rougit.
- **M3** — `resyncActiveGroupedTab` sans `!refreshing` → le test 2 rougit.
- **M4** — `beforeNavigate` n'annule plus → le test 3 et l'E2E rougissent.
- **M5** — un des quatre sites d'export sans le contrôle de l'onglet → le cas correspondant du test 4 rougit (une mutation par site).
- **M6** — le `finally` du grand livre ne rabaisse plus `refreshing` → le cas d'échec du test 5 rougit.
- **M7** — `ledgerPeriodInvalid` non recalculé dans `selectTab` → le test 6 rougit.
- **M8** — `urlForTab` rend de nouveau la clé en vol → le test 7 rougit.
- **M9** — `activeBusy` retiré du bouton CSV → le test 8 rougit.

## Tâches

- [ ] Branche `story/78-4-ecran-rapports` depuis `epic/78-bugs-simples`.
- [ ] **Tâche 1 — reproduire** #1723 (D7, Vitest rouge puis, si possible, à la main sur base jetable) et #1716 (E2E rouge) ; consigner le constat au Dev Agent Record. Une issue non reproduite sort de la story.
- [ ] Tests 1 à 9 en rouge, puis D1 à D8.
- [ ] Mutations M1 à M9.
- [ ] Catalogues i18n (une clé, quatre locales) ; recompte de `sitesTotal`.
- [ ] **Captures** ; manuel FR.
- [ ] Gate frontend complet (`npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`) ; E2E complet à la clôture. **Pas de gate Rust : dit au compte rendu.**
- [ ] Greper le symptôme (§ *Propagation post-patch*) : `grep -nE "loading = true" '+page.svelte'` (les trois branches), `grep -nE "errorMsg = (formatError|i18nMsg)" '+page.svelte'` (tout site posé après un `await`), `grep -rn "ledgerPeriodInvalid" frontend/src`.
- [ ] **Détecteur par exécution** (§ *Inventaires*) pour D6 : une sonde qui rejette **chaque** export après un changement d'onglet ; le compte rendu cite la sonde positive.

## Catalogues i18n

- **Une clé** : `reports-ledger-period-incomplete`, dans le **bloc de l'Epic 78** des quatre catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), sous l'intitulé `# --- Epic 78 — Story 78-4 (#1721) : invite du grand livre ---`, en fin de fichier. Un conflit avec un autre epic se résout en gardant les deux côtés.
- Textes : fr « Complétez les deux dates pour afficher le grand livre de ce compte. » ; de « Vervollständigen Sie beide Daten, um das Hauptbuch dieses Kontos anzuzeigen. » ; it « Completi le due date per visualizzare il libro mastro di questo conto. » ; en « Fill in both dates to show this account's general ledger. » (à relire pour la terminologie déjà employée par les catalogues).
- **⚠️ `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` se recompte** : le nouvel appel `i18nMsg` compte pour un site ; ne pas deviner, **recompter depuis la source** par le test lui-même, avec son périmètre au Dev Agent Record. Le compteur se recompte aussi **après la fusion** des autres stories de l'epic (conflit attendu, résolu par recomptage).

## Manuel, captures

- **Manuel FR** (`docs/manual/fr/user-manual.tex`, § *Grand livre*, puces « Compte facultatif », l. ~4927) : la règle visible est l'invite. **Ajouter**, en phrases de 25 mots au plus et sans « depuis la version X » : « Un compte choisi se charge seul quand les deux dates sont complètes. Si une date manque, une ligne le dit sous les dates. » Les autres défauts **alignent le code sur le manuel**, qui dit déjà : rapport précédent grisé pendant un rechargement, exports indisponibles pendant un chargement, début après fin signalé sous les dates (l. 4605-4627) ; **vérifier le PDF aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre ces trois phrases. Les dossiers `docs/manual/{de,it,en}/` ne contiennent qu'un `README.md` : rien à y modifier.
- **Captures** (§ *Recette visuelle*), thème clair, base de démonstration, hors dépôt (`kesh-gate-logs/`), recadrées sur la zone, jointes au Dev Agent Record et au prompt de la revue :
  1. grand livre, adresse `from` > `to` : message sous les dates, *Générer* grisé ;
  2. grand livre, compte choisi, une date vidée : l'invite ;
  3. grand livre filtré pendant un rechargement : ancien rapport grisé (réseau ralenti), puis après la réponse ;
  4. balance âgée pendant un rechargement : bouton *Exporter CSV* grisé, puis rouvert.

## Notes de version

- Rapports : une adresse du grand livre dont le début est après la fin n'est plus envoyée au serveur ; le message l'explique sous les dates. Au rechargement du grand livre filtré, de la balance âgée et des rapports par compte analytique, l'ancien rapport reste affiché, grisé. L'erreur d'un export ne paraît plus au-dessus d'un autre rapport, l'export CSV de la balance âgée est grisé pendant un rechargement, et un clic sur *Rapports* du menu n'ajoute plus d'entrée d'historique quand le Bilan est déjà affiché.

## Points à confirmer par le Project Lead

- **Le regroupement de huit issues** (voir « Story ») : à défaut, ne garder que #1711 et #1726, les sept autres retournant à la file.
- **Texte de l'invite** (D2) : phrase nouvelle, quatre langues ; relue avant la clôture.
- **Aucune issue n'est déjà corrigée** : les huit défauts ont été relus au code de `origin/main` le 2026-12-03 ; aucun paragraphe « Issues à fermer » pour cette fiche.

## Écartée du périmètre

- **#1720** (option du triage) : non lue ici, hors de la liste de la story.
- **#1641** (changement de vue du bilan) : voisine de #1715, **non reprise** ; à lire pour ne pas rouvrir le même chemin.

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), huit défauts revérifiés au code de `origin/main` (v0.23.0) ; numéros de ligne des issues périmés, recalés. Validation à lancer (§ *Review Iteration Rule*).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
