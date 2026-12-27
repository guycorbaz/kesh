# Story 119-5 : rapports, retour après connexion et contrôle des milestones (lot de 8 bugs simples et un outil)

Status: draft

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-5*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Ni migration, ni changement d'API, ni code de TVA.*

## Story

En tant que comptable qui lit et partage ses rapports,
je veux que l'écran montre le rapport demandé, dise pourquoi il ne charge rien et me ramène au lien ouvert après la connexion,
afin de ne pas lire un chiffre pour un autre ni chercher deux fois la même page.

## Comment lire cette fiche

- **Une section par issue, indépendante**, sauf § 1 et § 5 (même drapeau de période : § 1 d'abord).
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les § 1 à § 5 touchent une page délicate : **#1716, #1720 et #1723 (historique, gestes du pointeur) n'y entrent pas.** Aucun geste de cette fiche n'ajoute d'écriture d'adresse.

Chemins : `P` = `frontend/src/routes/(app)/reports/+page.svelte`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #1711 | P3 | `P` |
| 2 | #1715 | P3 | `P` |
| 3 | #1717 | P4 | `P` |
| 4 | #1719 | P4 | `P` |
| 5 | #1721 | P4 | `P`, quatre catalogues |
| 6 | #1714 | P3 | `routes/(app)/+layout.ts`, `routes/login/+page.svelte`, `lib/shared/navigation/return-path.ts` (neuf) |
| 7 | #1487 | P4 | `kesh-db/src/repositories/fx_revaluation.rs`, `kesh-api/src/routes/fx_revaluation.rs` |
| 8 | #1442 | P4 | `kesh-report/src/project_report.rs` (venue de la 119-1) |
| 9 | outil | — | `scripts/controle-milestones.sh` (neuf) |

Cinq modules de production : page des rapports, connexion, `kesh-db`, `kesh-api`, `kesh-report`. Le script n'est pas livré.

**Tests du frontend, § 1 à § 5** : `reports-page-55-2.test.ts` (grand livre) ou `reports-page-url.test.ts`, par leur montage existant.

## § 1 — #1711 : une période « début après fin » part au serveur

**Défaut.** `ledgerQuery()` (`P`, « Construit la query du grand livre ») ne demande que deux dates non vides. Une adresse complète dont le début suit la fin est donc demandée ; `applyUrl` pose même `ledgerPeriodInvalid = false`. *Générer* reste actif sous le message.

**Correctif.**

- `ledgerQuery()` rend `null` si `!ledgerPeriodValid()`. `generateLedger`, `generate` et `fieldsKey` en dépendent déjà et traitent ce `null` ;
- sortir de `commitLedger` le calcul du drapeau dans une fonction `updateLedgerPeriodInvalid()`, sœur de `updatePeriodInvalid`, et l'appeler dans `applyUrl` à la place du `= false` ;
- *Générer* : `disabled={!ledgerPeriodValid()}`. `generateLedger` sort sans rien faire si la période n'est pas valable, avant d'effacer l'écriture surlignée.

L'adresse reçue reste telle quelle : `applyUrl` la réécrit déjà à l'identique quand `fieldsKey` rend `null`.

**Test rouge.** Adresse `tab=general-ledger&from=2026-12-31&to=2026-01-01`, avec et sans compte : aucun appel, le message sous les dates, adresse inchangée ; sans compte, *Générer* inactif (avec un compte, le bouton n'est pas affiché). Date corrigée : avec un compte, Entrée lance un appel ; sans compte, *Générer* redevient actif.

**Manuel.** Rien de neuf : le message existe déjà.

## § 2 — #1715 : un clic interrompt le rechargement d'un autre onglet

**Défaut.** `resyncActiveGroupedTab` (`P:386`) n'attend que `loading`. Un rechargement grisé (`refreshing`) d'un autre onglet est interrompu par la redemande.

**Correctif.** La condition devient `displayed && !loading && !refreshing && !displayedMatchesView(activeTab)`. Le test sur `inFlightTab` tombe : une demande de cet onglet pose toujours l'un des deux drapeaux. `afterGeneration` rattrape l'onglet à la fin de la demande.

**Test rouge** (`reports-page-groupes.test.ts`) : bilan en rechargement, clic sur la balance dont la vue a changé : aucune demande de la balance avant la réponse du bilan, puis une seule. La réponse du bilan est gardée.

**Manuel.** Rien.

## § 3 — #1717 : l'erreur d'un export s'affiche au-dessus d'un autre rapport

**Défaut.** `exportReport` (trois branches) et `exportAgedCsv` posent `errorMsg` après une attente, sans regarder l'onglet.

**Voulu.** Sur l'onglet de départ, rien ne change. Sur un autre, l'échec se dit par une notification, qui nomme le rapport : jamais en silence.

**Correctif.** Une fonction `exportFailed(tab, e)` remplace les quatre blocs identiques : elle calcule le texte comme aujourd'hui, puis `errorMsg` si `activeTab === tab`, sinon `notifyError(<nom de l'onglet>, <texte>)` (`$lib/shared/utils/notify`). `tab` est relevé avant l'attente. Le nom vient de `tabs` ; aucune clé neuve.

**Test rouge.** Un cas par branche : export lancé, autre onglet, échec → pas de message au-dessus du rapport, une notification. Contre-preuve : sans changer d'onglet, le message d'aujourd'hui, pas de notification.

**Manuel.** `rapports-comptables.tex`, paragraphe des exports : « Si un export échoue alors que vous avez changé d'onglet, un avis le dit et nomme le rapport. »

## § 4 — #1719 : le rapport disparaît pendant son rechargement

**Défaut.** Dans `generate()`, les branches grand livre, balance âgée et compte analytique posent toujours `loading = true`. L'ancien rapport cède la place à « Chargement… ». Le manuel promet pourtant qu'il reste, grisé (`rapports-comptables.tex:23-24`).

**Correctif.** Dans les trois branches, comme dans la branche classique : `if (isDisplayed(myTab)) refreshing = true; else loading = true;`, et `refreshing = false` dans le `finally`. `isDisplayed` connaît déjà les huit onglets. Les exports sont éteints par `activeBusy`, qui lit les deux drapeaux.

**Test rouge.** Un cas par branche : rapport affiché, nouvelle demande retenue → l'ancien est là, grisé (`report-content`, `opacity-60`), exports inactifs ; à la réponse, le neuf. Premier chargement : « Chargement… », inchangé.

**À contrôler.** La vue du grand livre n'est plus démontée d'une demande à l'autre. Le surlignage d'une écriture (`GeneralLedgerView.svelte:76-124`) se règle sur une clé tirée du rapport : un cas de test passe d'une écriture surlignée à une autre du même compte, et attend le centrage sur la seconde. S'il échoue, la branche du grand livre sort et les deux autres restent.

**Manuel.** Rien : la phrase devient vraie.

## § 5 — #1721 : le grand livre ne dit pas pourquoi il ne charge rien

**Défaut.** `selectTab` ne recalcule pas le drapeau du grand livre. Avec un compte choisi et une date vide ou incomplète, rien ne charge, *Générer* n'est pas proposé, et rien ne le dit.

**Correctif.**

- `selectTab` appelle `updateLedgerPeriodInvalid()` (§ 1), à côté de `updatePeriodInvalid()`, après le préremplissage des dates ;
- quand un compte est choisi et qu'une des deux dates n'est pas complète (`!estDateStockable`), un texte `role="status"` sous les dates : « Complétez les deux dates pour afficher ce compte. » Clé neuve `reports-ledger-period-incomplete`, quatre catalogues. Il ne s'affiche pas avec le message « début après fin ».

**Test rouge.** Dates inversées, autre onglet, retour : le message est là. Compte choisi, « Au » vidé : l'invite ; date remise : elle disparaît et le compte se charge. Tous les comptes : pas d'invite.

**Manuel.** `rapports-comptables.tex:345`, *Compte facultatif* : « Tant qu'une des deux dates manque, Kesh le dit et n'affiche rien. »

## § 6 — #1714 : après la connexion, on arrive à l'accueil et non au lien ouvert

⛔ **Axe à nommer dans chaque revue : une redirection vers un autre site serait une faille, donc un P1.**

**Défaut.** `routes/(app)/+layout.ts:11` renvoie à `/login` sans l'adresse demandée ; `routes/login/+page.svelte`, `handleLogin`, fait toujours `goto('/')`.

**Correctif.**

1. `+layout.ts` : dans la branche non connectée seulement, `redirect(302, '/login?next=' + encodeURIComponent(url.pathname + url.search))` ; `/login` nu si la page demandée est l'accueil. **Ne lire `url` que dans cette branche** : la lire plus haut ferait rejouer le `load` à chaque navigation.
2. Fonction pure `returnPath(raw: string | null, origin: string): string`, dans `return-path.ts`. Elle rend `/` au moindre doute, sinon `pathname + search` **de l'adresse résolue**, jamais le texte reçu :
   - `raw` vide, absent ou qui ne commence pas par `/` → `/` (sans cette ligne, `https:site.example` se résout en page de Kesh) ;
   - `new URL(raw, origin)` ; si elle lève → `/` ;
   - `url.origin !== origin` → `/` ;
   - `url.pathname` commence par `//` → `/`. **Nécessaire** : `/.//site` se résout sur la même origine, mais son chemin, `//site`, sortirait de Kesh ;
   - chemin décodé (`decodeURIComponent` ; s'il lève → `/`) égal à `/login`, ou commençant par `/login/`, `/api/` ou `//`, ou contenant `\` → `/`.
3. `handleLogin` : `await goto(returnPath($page.url.searchParams.get('next'), window.location.origin))`.

**Ne changent pas** : la fin de session constatée par un appel (`api-client.ts`, `?reason=session_expired`) ou par l'inactivité (`session-idle.svelte.ts`, `?reason=idle`), qui mènent à l'accueil, la déconnexion, l'assistant, la restauration. **Une session finie, puis une page rechargée ou un lien ouvert, passe en revanche par `+layout.ts`** : on y revient. Après la connexion, les gardes de rôle et de l'assistant s'appliquent comme à toute adresse.

**Test rouge.** `return-path.test.ts`, une ligne par forme.

| Reçu | Rendu |
|---|---|
| `/reports?tab=journals&from=2026-01-01` | le même |
| `//site.example`, `///site.example` | `/` |
| `/\site.example`, `\\site.example` | `/` |
| `https://site.example/x`, `https:site.example`, `javascript:alert(1)`, `data:text/html,x` | `/` |
| `%2F%2Fsite.example`, `/%2Fsite.example`, `/%5Csite.example` | `/` |
| `/<tabulation>/site.example`, `/<saut de ligne>/site.example`, espace en tête | `/` |
| `/.//site.example`, `/x/..//site.example` | `/` |
| `/login`, `/login?next=/login`, `/%6Cogin` | `/` |
| `/api/v1/companies/current` | `/` |
| `null`, chaîne vide, `%` seul | `/`, sans exception |

La règle a été jouée à la rédaction sur ces formes, hors du dépôt : toutes restent sur la même origine.

Une propriété, sur toutes les lignes : `new URL(rendu, origin).origin === origin`.

`login-page.test.ts` : connexion réussie avec `next` interne → `goto` sur cette adresse ; avec `//site.example` → `/` ; sans → `/`. Un test du `load` : non connecté, l'adresse et sa recherche passent, encodées. **E2E** (`auth.spec.ts`) : ouvrir `/reports?tab=journals` sans session, se connecter, arriver aux journaux.

Les specs qui attendent `/login` emploient une expression sans ancre de fin : elles restent vertes.

**Manuel.** `premiers-pas.tex`, § *Se connecter*, règles : « Si vous ouvrez un lien vers une page de Kesh sans être connecté, Kesh vous y mène après la connexion. Il en va de même si vous rechargez une page après la fin de votre session. Mais si vous vous déconnectez, ou si Kesh, resté ouvert, met lui-même fin à la session, vous arrivez à l'accueil. »

## § 7 — #1487 : la réévaluation d'un compte soldé se dit « non réalisé »

**Défaut.** `revaluation_label` (`fx_revaluation.rs:597-615`) écrit toujours « (non réalisé) ». Un compte dont le solde en devise est nul, mais qui garde un reste en francs, porte un écart réalisé.

**Correctif.** Un paramètre de plus, `realise: bool`, vrai si `line.devise_net.is_zero()` : « (réalisé) » au lieu de « (non réalisé) ». Les deux appelants le passent : l'aperçu (`kesh-api/src/routes/fx_revaluation.rs:525`) et la passation (`fx_revaluation.rs:910`). **Seul le texte change** : ni montant, ni compte, ni écriture passée. Le commentaire de la fonction suit.

**Test rouge.** `kesh-db/tests/fx_revaluation.rs` : compte à 0 en devise et 12.30 en francs → l'écriture passée dit « (réalisé) » ; un compte au solde en devise non nul dit « (non réalisé) ». L'aperçu rend le même texte (`fx_revaluation_e2e.rs`). Les tests qui attendent « (non réalisé) » restent verts ; les trois appels unitaires (`:1078-1103`) reçoivent `false`.

**Manuel.** `comptabilite-multi-devises.tex`, § *La réévaluation de fin d'exercice* : « gains ou pertes non réalisés ; réalisés quand le compte n'a plus de solde en devise, et le libellé de l'écriture le dit ».

## § 8 — #1442 : le rendement s'arrondit au pair

**Défaut.** `rendement_pct` (`crates/kesh-report/src/project_report.rs:438`) emploie `round_dp(2)`, arrondi au pair : 12,345 donne 12,34.

**Correctif.** `round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)`, comme `homepage_summary.rs:466`.

**Test rouge.** Unitaire : revenus 123.45, coût 1000 → 12.35 (12.34 aujourd'hui) ; revenus −123.45 → −12.35.

**Commentaires** qui disent l'arrondi « au pair » : `kesh-report/src/csv.rs:3099-3101` (exemple `12.34%` compris) et `pdf.rs:5320`.

**Manuel.** `comptabilite-analytique.tex:317` (R047) : « à deux décimales, arrondi commercial ».

## § 9 — L'outil : `scripts/controle-milestones.sh`

Demandé par Guy le 2026-12-27. Il sert avant chaque release et à la rétrospective.

```sh
scripts/controle-milestones.sh <milestone> <borne>..<tête> [--pr <N>]
```

**Lecture seule.** Il ne change rien et ne décide pas : une issue citée n'est pas forcément réglée, et la dernière ligne de sa sortie le dit.

**Ce qu'il lit.**

- `git log <borne>..<tête> --format=%B` ; la borne et la tête sont d'abord vérifiées par `git rev-parse --verify` ;
- `gh issue list --state all --limit <L> --json number,title,state,closedAt,milestone`, qui ne rend pas les PR ; `L` vaut 10000, réglable par variable pour le test ;
- `gh api --paginate 'repos/{owner}/{repo}/milestones?state=all&per_page=100'`, pour établir que celui demandé existe. `state=all` va dans l'adresse : passé par `-f`, il ferait un POST. Les pages arrivent à la suite, un tableau chacune : `jq` les lit toutes ;
- avec `--pr`, `gh pr view <N> --json body`.

**Ce qu'il extrait.** Les numéros qui suivent `refs` ou un mot-clé de fermeture (la règle de CLAUDE.md : `close[sd]?|fix(e[sd])?|resolve[sd]?`), avec ou sans deux-points (« closes: #12 »), sans égard à la casse, listes comprises (« refs #12, #13 », « closes #1666, closes #2248 »). Un numéro sans mot-clé n'est pas pris : « (#2250) » en fin de titre est la PR. Un numéro cité absent de la liste des issues est une PR ou un numéro inconnu : dit à part, jamais compté comme un écart.

**Trois listes**, chaque issue avec son titre, son état et son milestone ; une liste vide se dit « aucune ». Les deux premières sont des **écarts** et comptent au code de sortie ; la troisième est **à relire** et n'y compte pas.

1. **citées et traitées, mais rattachées à un autre milestone ou à aucun**. « Traitée » : fermée depuis la borne, ou citée par un mot-clé de fermeture ;
2. **rattachées au milestone, mais non citées** ;
3. *à relire* : **fermées depuis la borne, mais non citées, sans milestone ou dans un autre**. La campagne de vérification en ferme à chaque release, corrigées de longue date ou sans objet : aucun milestone à venir ne leur convient. Une citation oubliée s'y voit aussi.

« Depuis la borne » : `closedAt` après la date du commit de la borne, les deux comparés **en secondes** (`fromdateiso8601` et `git log -1 --format=%ct`) ; les textes n'ont pas le même fuseau.

**Deux lignes d'information**, avec les numéros, hors du code de sortie :

- **issues d'une version déjà publiée** (milestone dont le titre est un tag existant, autre que celui demandé) : elles sortent des listes 1 et 3. Le squash de la release précédente ferme les siennes juste **après** la date de son tag : 64 dans la minute pour la v0.29.0. Pour celles que rien ne cite, le nombre suffit ;
- **citées, ouvertes, dans un autre milestone** : citées en passant ou traitées en partie. À relire, car l'une peut être corrigée et oubliée.

**Le code 0 est atteignable** (règle jouée à la rédaction, hors du dépôt, sur les issues réelles) : au jour de la v0.29.0, corps de la PR compris, il restait un seul écart, #2195. Sur `v0.29.0..main` au 2026-12-27, 52 : les 51 issues fermées sans porter v0.29.1, et une du milestone que rien ne cite. C'est ce que l'outil doit montrer. **Avant la fusion, le lancer avec `--pr`** : sans le corps de la PR, la liste 2 a de faux écarts (huit pour la v0.29.0).

Sans `--pr`, la sortie dit que le corps de la PR n'a pas été lu.

**Codes de sortie** : 0, aucun écart ; 1, au moins un écart ; **2, panne**. Est une panne : argument manquant, `gh` ou `jq` absent, `gh` en échec, réponse illisible, milestone ou plage inconnu, plage vide, liste qui atteint sa limite. Une panne n'affiche aucune liste : un résultat partiel passerait pour un contrôle.

**Test.** `scripts/tests/controle-milestones.test.sh`, sur le modèle de `ci-npm-audit.test.sh` : un dépôt jetable et un `gh` factice en tête du `PATH`. Le `gh` factice **refuse et consigne** toute commande hors des trois commandes `gh` ci-dessus, et toute `gh api` avec `-X`, `--method`, `-f`, `-F` ou `--input` ; le test échoue si ce journal n'est pas vide. Cas :

- aucun écart → 0 ;
- un cas pour chacune des listes 1 et 2 → 1, l'issue et son milestone affichés ; liste 1 : une issue fermée citée par `refs`, et une issue ouverte citée par `closes` ;
- liste 3 seule → **0**, l'issue affichée ;
- **fermée 2 secondes après la borne, au milestone de la borne → 0**, comptée à la ligne d'information ; la même sans milestone et citée → 1 ;
- ouverte, citée par `refs`, dans un autre milestone → 0, son numéro affiché ;
- liste à virgules ; `close #N`, `fix #N`, `closes: #N` ; PR citée ; milestones sur deux pages ; fermeture à une heure de la borne, dans un autre fuseau ; mot-clé en majuscule ; numéro inconnu ;
- `--pr` : une issue citée par le seul corps de la PR ;
- chaque panne → 2, sans liste.

**CI.** Une étape dans `ci.yml`, à côté de « Test du filtre de normalisation du schéma de test ». `shellcheck-scripts.sh` couvre le script sans changement. Usage et codes de sortie à `docs/ci.md`. Ni jeton ni appel réel à GitHub en CI.

## Recoupements

Relus le 2026-12-27 par `git diff --name-only origin/main...<branche>`.

| Branche | Fichier commun | Suite |
|---|---|---|
| TVA (`8e056edc9`), Epic 41 (`08ae2848f`), Epics 80 et 116 | `rapports-comptables.tex` | autre bloc |
| Epics 80 et 116 | `comptabilite-multi-devises.tex`, `comptabilite-analytique.tex` ; Epic 80 : `premiers-pas.tex` | autre bloc |
| toutes | quatre catalogues, `i18n-keys.test.ts` | chacun son bloc ; compteurs recomptés |
| **Epic 115** (contributeur, en cours) | aucun fichier annoncé ici | **le second arrivé adapte** ; à recontrôler à la clôture |

Aucun fichier de production de cette fiche n'est changé par ces branches, ni par la 118-8.

## Tâches

- [ ] 0. Rejouer les prémisses et les lignes citées.
- [ ] 1 à 8. Une par section : test rouge, correctif, manuel, commit.
- [ ] 9. Le script, son test, l'étape de CI, `docs/ci.md`. Le lancer une fois pour de vrai sur `v0.29.0..<tête>` et joindre sa sortie au Dev Agent Record.
- [ ] 10. Greper chaque symptôme : autre `goto` ou `location` qui suit un paramètre d'adresse ; autre `round_dp(` d'un pourcentage affiché. Un site hors des fichiers ci-dessus se relève, il ne s'ajoute pas.
- [ ] 11. Compteurs i18n recomptés depuis la source.
- [ ] 12. Recette visuelle, base de démonstration, captures hors du dépôt : dates inversées et *Générer* inactif (§ 1), notification d'export (§ 3), grand livre, balance âgée et rapport analytique grisés (§ 4), invite (§ 5).
- [ ] 13. Gates Rust et frontend complets, E2E complet à la clôture ; `textes_coherents` lancé, non modifié.

## Notes de version (à reprendre au CHANGELOG)

- Ouvrir un lien vers une page de Kesh sans être connecté y mène après la connexion.
- Rapports : le grand livre, la balance âgée et les rapports par compte analytique restent à l'écran, grisés, pendant leur rechargement.
- Grand livre : une période inversée n'est plus demandée ; une date manquante est signalée.
- Rapports : l'échec d'un export ne s'affiche plus au-dessus d'un autre rapport.
- Réévaluation des devises : l'écart d'un compte soldé en devise se dit « réalisé ».
- Rendement par compte analytique : arrondi commercial.

## Angles morts assumés

- § 1 : le rapport affiché avant une adresse inversée reste à l'écran, avec sa propre période en tête.
- § 6 : l'ancre (`#…`) d'un lien est perdue ; un `load` ne peut pas la lire.
- § 6 : une session dont Kesh, resté ouvert, constate la fin ramène à l'accueil.
- § 6 : après une déconnexion, *Précédent* puis un rechargement retiennent la page de l'utilisateur précédent ; celui qui se connecte ensuite y arrive. Les droits et la société restent contrôlés : il n'y voit que ce qui est à lui.
- § 7 : les écritures déjà passées gardent leur libellé.
- § 9 : une issue citée sans mot-clé n'est pas vue ; la liste 2 la montre si elle est au milestone, la liste 3 si elle est fermée.

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #1442 vient de la 119-1 ; § 6 refuse aussi un chemin résolu qui commence par `//` ; § 9 ajoute `jq` et la plage vide aux pannes.
- 2026-12-27 : validation P1 (Sonnet), 0/0/1/5, remédiée. M1 : au § 6, le manuel distingue Kesh resté ouvert (accueil) d'une page rechargée ou d'un lien ouvert (retour à la page). L1 à L5 : commentaires « au pair », règle d'extraction et requêtes du script, bouton *Générer*, un angle mort. Passe ciblée à suivre.
- 2026-12-27 : passe 2 ciblée (Opus) sur `1ef541723`, 0/0/1/2, remédiée. M1 : au § 9, le code de sortie ne compte que les listes 1 et 2 ; les issues d'une version publiée et celles que rien ne cite s'affichent sans compter, sans quoi le contrôle serait toujours rouge. L1 (déconnexion voulue au manuel) et L2 (trois commandes `gh`) : textes. Passe ciblée à suivre.

## Dev Agent Record

*(à remplir au développement)*
