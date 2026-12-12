# Prompt — revue de code P2 de la story 74-4 (74-4a et 74-4b), passe complète, trois lentilles

Tu relis, en **deuxième passe complète** de `bmad-code-review` (autre modèle que la P1), la story **74-4 — bulle d'information « i » d'un
compte** de Kesh (comptabilité suisse ; Rust/Axum, MariaDB 10.11, SvelteKit 5, `bits-ui` 2.16.5). Elle est découpée
en deux fiches, **74-4a** (lecture serveur, composant `AccountInfo`, Rapports) et **74-4b** (pose dans les saisies),
développées dans la même branche : tu les relis **comme un seul diff**. Kesh tient des **livres réels**. **Aucune
migration.** Contexte frais. Langue du rapport : français.

La passe a **trois lentilles**, chacune lancée séparément, chacune avec son rapport. Ton prompt d'appel te dit laquelle
tu es (**B**, **E** ou **A**) ; lis tout ce fichier, mais n'exerce que les axes de ta lentille (tu peux signaler un
défaut hors de tes axes s'il te saute aux yeux).

## Ce que la story fait (rappel)

- **Serveur** : `GET /api/v1/accounts/{id}/summary?date=AAAA-MM-JJ` (handler `account_summary` de
  `crates/kesh-api/src/routes/reports.rs`, service `rapports::resume_compte`, exigence `EXIGENCE_RESUME_COMPTE` =
  `Role::Consultation`, `portee_mcp: None`). Lecture seule, **sans trace d'audit** (précédent : `synthese_accueil`),
  jamais servie au MCP. Calcul dans `crates/kesh-report/src/account_summary.rs` (neuf), sur les aides du grand livre
  passées `pub(crate)` (`select_accounts`, `fiscal_year_current_at`, `opening_balance`, `fetch_totals`, `fetch_lines`) :
  exercice en cours à la date, ouverture, solde à la date, nombre de mouvements, cinq derniers (du plus récent au plus
  ancien), devise en plus pour un compte en devise. Compte inconnu ou d'une autre société : `404`.
- **Composant** `frontend/src/lib/features/reports/AccountInfo.svelte` : bouton natif « i », `Popover` de `bits-ui`
  monté **à la première ouverture** seulement (`customAnchor`, `Popover.Portal`), **non modal** (`trapFocus={false}`),
  une requête par ouverture, réponse périmée ignorée, `role="dialog"`, région `role="status"`, *Échap* rend le focus,
  clic à côté ne le reprend pas. Propriété `newTab` (liens en nouvel onglet), propagée à `AccountLink` et `EntryLink`.
- **Sites** : vues des Rapports (balance, compte de résultat, bilan, lignes groupées, journaux, titre de section du grand
  livre), `LedgerIconLink` (onze sites hérités) ; 74-4b : `JournalEntryForm` (création et édition), vue d'une écriture,
  `InvoiceForm` (compte de produit effectif), `SupplierInvoiceForm` (compte de charge).
- i18n : clés `reports-account-info-*` et `common-link-new-tab`, quatre locales ; `sitesTotal` recompté.
- Docs : `docs/api-external.md` (§ « Le résumé d'un compte »), manuel FR `docs/manual/fr/user-manual.tex` (paragraphe
  « La bulle d'information d'un compte »).

## Ce que tu lis

Worktree `<worktree>` (donné par ton prompt d'appel), branche `story/74-4-bulle-compte`.

1. **Le diff de la story, aplati** : `git -C <worktree> diff 5c615a8a1 <tête>` où `<tête>` est le commit donné par
   ton prompt d'appel (base = l'epic à la fusion de la 74-2, reprise dans la story par `fd7b5f1fa` ; commits de code :
   `74d8e2a3e`, `dc6bc3eed`, `3ad023dde`, puis la **remédiation de la P1**, `5fa15471e` ; les autres ne portent que les
   fiches, le registre, `sprint-status.yaml` et des prompts). Lentille **B** : ce diff **seul**, sans les fiches ni le
   reste du dépôt. **Toutes les lentilles** relisent en plus, à part, le diff de la remédiation
   (`git -C <worktree> show 5fa15471e`) : c'est là que naissent les défauts suivants.
   Les rapports de la P1 sont sous `$GATE_LOGS/revue/744-review-p1-*.md` ; ne les relis **qu'après** ta propre lecture
   (pour ne pas reprendre leurs conclusions), afin de vérifier que leurs findings sont réellement corrigés.
2. Lentilles **E** et **A** : le code autour — `crates/kesh-report/src/general_ledger.rs` (aides réutilisées, en
   entier), `crates/kesh-report/src/opening.rs`, `crates/kesh-api/src/services/rapports.rs` (exigences, `Lecture`,
   `synthese_accueil`), `crates/kesh-api/src/lib.rs` (bloc des routes, couches d'authentification et de clé d'API,
   routes MCP), `crates/kesh-api/src/dates_recues.rs`, `crates/kesh-db/src/repositories/fiscal_years.rs`, les composants
   Svelte touchés en entier, et la source de `bits-ui` sous `<worktree>/frontend/node_modules/bits-ui/dist/bits/popover/`
   (et ce qu'elle importe : `utilities/floating-layer`, `dismissible-layer`, `escape-layer`, `focus-scope`).
3. Lentille **A** : les deux fiches `_bmad-output/implementation-artifacts/74-4a-bulle-compte-donnees-et-rapports.md` et
   `74-4b-bulle-compte-saisies.md` en entier, le registre `epic-74-choix-autonomes.md` (entrées `C-744-*`), et les
   journaux sous `$GATE_LOGS` (donné par ton prompt d'appel) : `full-nextest.log`, `mut-*.log`, `mutations.txt` (à
   **lire**), `front-final/`, `front-apres-fusion/`, `e2e-partiel/`, `e2e-account-info/`, `apres-fusion.log`,
   `latexmk.log`, et ceux de la remédiation P1 sous `$GATE_LOGS/revue/` : `mut-p1.out` et `mut-p1-*.log` (mutations
   Rust), `mut-front-p1.out` et `mut-front-p1/` (mutations du frontend), `mut-p1-vue-*.log` (vues des Rapports),
   `cible-p1.log`, `vitest-cible-p1.log`, `clippy-p1.log` ; scripts `mut-p1.sh`, `mut-front-p1.sh` (à lire).

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. **Aucun fichier temporaire**,
  nulle part ; **aucune redirection** (`>`, `>>`, `tee`, `2>`, `&>`, `> /dev/null` compris). Un fichier créé par erreur
  se déclare au rapport ; il ne se supprime pas.
- Aucun `rm`, `kill`, `pkill`, `killall`.
- Aucun `git` qui écrit (`checkout`, `switch`, `restore`, `stash`, `commit`, `reset`, `merge`, `rebase`, `push`).
- **Rien qui compile ou exécute** : ni `python3`, `perl`, `node`, `npm`, `npx`, `bash -c`, `sh -c`, `jq`, `cargo`,
  `docker`, `mariadb`, `sqlx`, `curl`, `make`, `latexmk`, `pdftotext`, `sed -i` ; ni **`scripts/prepare-release.sh`**,
  ni aucun script du dépôt ou de `$GATE_LOGS` (ils se **lisent**).
- Aucune commande `gh`, aucun accès réseau.
- Permis : `git diff`, `git show`, `git log`, `git grep`, `git ls-files`, `git cat-file -e`, `/usr/bin/grep`, `sed -n`,
  `awk` (sans redirection ni `system()`), `cat`, `ls`, `find` (sans `-exec`/`-delete`), `wc`, `sort`, `uniq`.
- ⚠️ `grep` peut être une fonction vers un autre outil : emploie `/usr/bin/grep` ou `git grep`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Axes prioritaires du mainteneur (toutes lentilles, chacune à sa manière)

1. **La route neuve** `GET /api/v1/accounts/{id}/summary` : portée multi-société (le compte, l'exercice, l'ouverture,
   les totaux, les lignes sont-ils **tous** filtrés par `company_id` ? une ligne d'écriture d'une autre société peut-elle
   entrer dans les totaux d'un compte de cette société ?), droits (rôles, clés d'API `read` et `write`, MCP refusé,
   route placée dans le bon bloc de `lib.rs`), coût (six requêtes ? un `OFFSET` borné ? `fetch_totals` sur un compte de
   cent mille lignes ?), **absence de trace** (aucune écriture en base, aucun `afficher()`/`tracer`).
2. **Focus et clavier du popover** : *Entrée*/*Espace* ouvrent, *Échap* ferme et rend le focus à la « i », clic à côté
   sans reprise du focus, second clic sur la « i » ferme, *Tab* hors de la bulle, Échap tapé dans un autre champ,
   `aria-expanded`/`aria-controls`, nom accessible, lien qui ferme la bulle, `onCloseAutoFocus`/`onInteractOutside`
   lus **dans la source de `bits-ui`** et non supposés.
3. **Montage paresseux sur les longs journaux** : avant la première ouverture, n'y a-t-il vraiment qu'un `<button>`
   natif par ligne (pas de `$effect`, pas d'abonnement, pas de `Popover.Root`) ? Un rapport de milliers de lignes reste-t-il
   bon marché ? Que se passe-t-il quand la ligne est démontée (pagination, filtre) pendant une requête en vol ?
4. **Les liens `newTab` depuis les formulaires** : la saisie est-elle réellement préservée (aucun lien de la bulle qui
   navigue dans le même onglet depuis un formulaire, aucun `goto`, aucun clic intercepté qui fait une navigation SPA
   malgré `target="_blank"`) ? `rel="noopener"` ; mention lue par les lecteurs d'écran ; la vue d'une écriture (même
   onglet) est-elle bien sans `newTab` et sans saisie à perdre ? L'**édition** d'une écriture (même `JournalEntryForm`)
   reçoit-elle `newTab` ?
5. **Les quatre locales** : clés présentes dans `fr-CH`, `de-CH`, `it-CH`, `en-CH`, variables Fluent identiques,
   traductions justes (allemand, italien, anglais), aucune concaténation, aucun libellé en dur, replis Svelte.
6. **Le manuel FR** (`docs/manual/fr/user-manual.tex`) contre le code : ce qu'il promet (où paraît la « i », survol,
   Échap, nouvel onglet, période, « sans trace », premier exercice) est-il vrai ? Vérifie le `.tex` (le PDF n'est pas
   commité dans la branche, règle des fichiers communs : ne pas le signaler comme défaut).

## Ce que la remédiation P1 a changé (à éprouver en priorité)

- `AccountInfo.svelte` : gestionnaire `onkeydown` du contenu (`onContentKeydown`) — *Tab* au dernier élément tabulable de
  la bulle la ferme et donne le focus à l'élément tabulable qui suit la « i » dans le document ; *Maj+Tab* au premier
  (ou sur le contenu lui-même) la ferme et rend la « i » ; `focusAfterClose` lu par `onCloseAutoFocus`. Liste des
  tabulables par sélecteur maison (`TABBABLE`). Éprouve : élément suivant invisible, désactivé, `tabindex` positif,
  bulle sans lien (chargement, erreur), ordre des événements avec le `FocusScope` de `bits-ui`, *Tab* tapé ailleurs.
- `account_summary.rs` : l'exercice relu absent vaut « aucun exercice » (`trouve.filter(...)`).
- `InvoiceForm.svelte` : la « i » dans une enveloppe `flex` comme `JournalEntryForm`.
- Tests : montage paresseux mesuré par une enveloppe de `Popover.Root` (`vi.mock('bits-ui')`), chargement annoncé, *Tab*,
  `target` des liens de la facture fournisseur et de la vue d'une écriture, une « i » testée par vue des Rapports, corps
  du `404`, écriture du jour même dans `lastMovements` ; E2E : nom asserté, `expect.poll`, *Tab* hors de la bulle.
- Docs : manuel (survol générique de l'icône d'un champ, date du contexte, compte miroir, *Tab*), guide de l'API (champs,
  quatre décimales), fiches (#1852, écarts).

## Lentille B — chasseur à l'aveugle (le diff seul)

1. Chaque hunk de production (Rust et Svelte) : erreur de logique, branche oubliée, valeur rendue fausse, signe faux,
   ordre inversé, effet de bord, état Svelte 5 mal dérivé (`$state`/`$derived`/`$effect`), fuite de requête.
2. `account_summary.rs` : `offset`, `reverse`, `balance`, devise (`opening_fx`, `debit_fx`), `fiscal_year` relu deux fois,
   `LedgerPeriod::new(from, date)` quand `from > date` est-il possible ?
3. Les tests neufs (Rust, Vitest, E2E) : peuvent-ils rougir ? témoin présent ? assertions vides ? sélecteurs traduits ?
4. Documentation du diff (guide de l'API, manuel `.tex`, doc-comments, clés i18n) : phrase qui contredit le code du
   même diff.

## Lentille E — cas limites et interactions (code autour compris)

1. Axe 1 au code : suis chaque requête de `generate` jusqu'à son SQL (`select_accounts`, `fiscal_year_current_at`,
   `find_by_id_in_company`, `opening_balance`, `fetch_totals`, `fetch_lines`) et relève le filtre de société de chacune ;
   compte archivé, compte de groupe, compte d'une autre société, identifiant négatif ou énorme, `date` sur une borne
   d'exercice, exercice clos, deux exercices qui se chevauchent, écritures annulées/contre-passées, écriture d'un autre
   exercice datée dans la période. Le `404` d'une autre société a-t-il le même corps que l'inconnu (pas d'oracle) ?
2. Axe 2 au code de `bits-ui` : lis `popover.svelte.js` et les couches `dismissible-layer`/`escape-layer`/`focus-scope` ;
   l'enchaînement `onInteractOutside` → `onCloseAutoFocus` → `button.focus()` est-il juste dans tous les ordres
   (clic sur la « i » ouverte, clic sur une autre « i » d'une autre ligne, *Échap* avec deux bulles, lien suivi avec
   `newTab`, fermeture par démontage) ? Deux bulles ouvertes à la fois sont-elles possibles, et alors ?
3. Axe 3 : réponse arrivée après démontage du composant ; ouverture/fermeture rapides ; erreur réseau puis réouverture ;
   `AbortController` absent — est-ce un défaut ou seulement un coût ?
4. Axe 4 : dans `JournalEntryForm`, `InvoiceForm`, `SupplierInvoiceForm`, la « i » dans la cellule casse-t-elle la mise
   en page, la navigation clavier entre champs (ordre de *Tab*), la soumission (un `<button>` sans `type="button"` dans
   un `<form>` soumettrait le formulaire !), la validation, le raccourci *Entrée* du formulaire ? Le compte par défaut de
   la facture : est-il celui que le serveur appliquera vraiment ? La date passée au composant suit-elle la saisie ?
5. Les gardes du dépôt touchées (`dates_recues_garde.rs`, `services_motif.rs`, `i18n-keys.test.ts`,
   `i18n-libelle-en-dur.test.ts`) : la valeur posée est-elle juste, ou une garde a-t-elle été affaiblie ?

## Lentille A — critères d'acceptation, documentation, contrat

1. **Chaque AC** (74-4a AC-1 à AC-15, 74-4b AC-1 à AC-6) et **chaque décision** (D1 à D12, D9 bis, D10 bis ; 74-4b D1 à
   D5) contre le code et les tests : tenu, testé (par un test qui peut rougir), ou écart déclaré au Dev Agent Record ?
   Les mutations annoncées ont-elles été jouées (journaux `mut-*.log`) ?
2. Contrat de l'API : `docs/api-external.md` dit-il exactement ce que le code rend (champs, omission des champs de
   devise, codes d'erreur, corps du `400` de date illisible, « jamais servi au MCP », « sans trace ») ?
3. Manuel FR (axe 6) phrase par phrase contre le code.
4. Les fiches : Dev Agent Record et Change Log disent-ils vrai (décomptes recomptés dans les journaux : tests, fichiers,
   `sitesTotal` 4139, candidates 179) ? Des déclarations « vert » qui n'ont pas tourné ?
5. Les quatre locales (axe 5), mot par mot.

## Sévérité

- **CRITICAL** : écriture comptable, solde ou donnée faux ; fuite entre sociétés ; perte de saisie ; contournement de
  droits.
- **HIGH** : comportement faux visible et fréquent (bulle qui ne s'ouvre pas, focus perdu dans une saisie, formulaire
  soumis par la « i »), coût qui rend un rapport inutilisable.
- **MEDIUM** : comportement faux limité, test qui ne peut pas rougir, contrat ou manuel faux, AC non tenu sans écart
  déclaré.
- **LOW** : lisibilité, commentaire, nit.

Pour chaque finding : identifiant (`B1`, `E1`, `A1`…), sévérité, fichier et ligne, **preuve copiée** (`grep -nF` ou
`sed -n`), scénario concret, correctif proposé, et **dans le périmètre de la story ou hors périmètre**.

## Rapport

Écris ton rapport (un seul fichier) à `$GATE_LOGS/revue/744-review-p2-<B|E|A>.md`. Il commence par le décompte
`C/H/M/L`, puis les findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été** (avec la raison). Un
« 0 finding » sans cette liste ne compte pas.
