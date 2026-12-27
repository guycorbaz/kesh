# Story 119-5 : rapports, retour après connexion et contrôle des milestones (lot de 8 bugs simples et un outil)

Status: review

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

**Il montre, il ne juge pas**, et il ne change rien. Trier les écarts des cas normaux a produit un défaut neuf à chaque passe de validation ; le milestone et l'état affichés suffisent au lecteur (décidé par l'orchestrateur le 2026-12-27).

**Ce qu'il lit.**

- `git log <borne>..<tête> --format=%B`, la borne et la tête vérifiées d'abord par `git rev-parse --verify` ;
- `gh issue list --state all --limit <L> --json number,title,state,closedAt,milestone`, qui ne rend pas les PR ; `L` vaut 10000, réglable par variable pour le test ;
- `gh api --paginate 'repos/{owner}/{repo}/milestones?state=all&per_page=100'`, pour établir que le milestone demandé existe. `state=all` va dans l'adresse : passé par `-f`, il ferait un POST. Les pages arrivent à la suite, un tableau chacune : `jq` les lit toutes ;
- avec `--pr`, `gh pr view <N> --json body`. Sans elle, la sortie dit que le corps de la PR n'a pas été lu.

**Une issue est citée** si son numéro suit `refs` ou un mot-clé de fermeture (la règle de CLAUDE.md : `close[sd]?|fix(e[sd])?|resolve[sd]?`), avec ou sans deux-points, sans égard à la casse, listes comprises, numéros séparés par une virgule **ou une espace** (« refs #12, #13 », « refs #12 #13 », la forme la plus fréquente du dépôt). « (#2250) » en fin de titre est la PR : pas pris. Un numéro cité absent de la liste des issues (PR, ou numéro inconnu) se dit à part, sur une ligne.

**Trois listes**, chacune avec son nombre ; chaque issue avec son numéro, son titre, son état et son milestone, « aucun » compris :

- **A** : citées, dont le milestone n'est pas celui demandé ;
- **B** : au milestone demandé, et ouvertes **ou** que rien ne cite ;
- **C** : fermées depuis la borne, que rien ne cite, et sans milestone **ou à « Plus tard »**. Une issue rattachée à une autre version n'y est pas : elle a déjà sa release.

« Depuis la borne » : `closedAt` après la date du commit de la borne, comparés **en secondes** (`fromdateiso8601` et `git log -1 --format=%ct`) ; les textes n'ont pas le même fuseau.

**Codes de sortie** : **0**, toutes les lectures ont abouti, quel que soit le contenu des listes ; **2**, panne, et **aucune liste** : un résultat partiel passerait pour un contrôle. Est une panne : argument manquant, `gh` ou `jq` absent, `gh` en échec, réponse illisible, milestone ou plage inconnu, plage vide, liste qui atteint sa limite.

**Test.** `scripts/tests/controle-milestones.test.sh`, sur le modèle de `ci-npm-audit.test.sh` : un dépôt jetable et un `gh` factice en tête du `PATH`. Le `gh` factice refuse et consigne toute commande hors des trois ci-dessus, et toute `gh api` avec `-X`, `--method`, `-f`, `-F` ou `--input` ; le test échoue si ce journal n'est pas vide. Cas :

- A : citée par `refs`, ouverte et sans milestone ; citée par le seul corps de la PR, à un autre milestone ;
- B : ouverte et citée ; fermée et non citée. Témoin : fermée, citée, au bon milestone → dans aucune liste ;
- C : fermée 2 secondes après la borne, date d'un autre fuseau. La même à « Plus tard » → présente. Témoins : fermée 2 secondes avant → absente ; rattachée à une autre version → absente ; fermée depuis la borne, sans milestone, mais citée → en A, absente de C ;
- « refs #12 #13 », où #13, ouverte et sans milestone, doit être en A ; la même liste à virgule ; `closes: #N`, majuscules, numéro d'une PR ;
- le milestone demandé à la seconde page ;
- une lecture en échec, pour chacune des trois commandes `gh`, et une liste qui atteint sa limite → 2, sans liste.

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

- [x] 0. Rejouer les prémisses et les lignes citées.
- [x] 1 à 8. Une par section : test rouge, correctif, manuel, commit.
- [x] 9. Le script, son test, l'étape de CI, `docs/ci.md`. Le lancer une fois pour de vrai sur `v0.29.0..<tête>` et joindre sa sortie au Dev Agent Record.
- [x] 10. Greper chaque symptôme : autre `goto` ou `location` qui suit un paramètre d'adresse ; autre `round_dp(` d'un pourcentage affiché. Un site hors des fichiers ci-dessus se relève, il ne s'ajoute pas.
- [x] 11. Compteurs i18n recomptés depuis la source.
- [x] 12. Recette visuelle, base de démonstration, captures hors du dépôt : dates inversées et *Générer* inactif (§ 1), notification d'export (§ 3), grand livre, balance âgée et rapport analytique grisés (§ 4), invite (§ 5).
- [ ] 13. Gates Rust et frontend complets, E2E complet à la clôture (frontend complet et Rust ciblé faits, voir le Dev Agent Record ; le gate Rust complet reste à jouer) ; `textes_coherents` lancé, non modifié.

## Notes de version (à reprendre au CHANGELOG)

- Ouvrir un lien vers une page de Kesh sans être connecté y mène après la connexion.
- Rapports : le grand livre et les rapports par compte analytique restent à l'écran, grisés, pendant leur rechargement.
- Grand livre : une période inversée n'est plus demandée ; pour un compte choisi, une date manquante est signalée.
- Rapports : l'échec d'un export ne s'affiche plus au-dessus d'un autre rapport.
- Réévaluation des devises : l'écart d'un compte soldé en devise se dit « réalisé ».
- Rendement par compte analytique : arrondi commercial.

## Angles morts assumés

- § 1 : le rapport affiché avant une adresse inversée reste à l'écran, avec sa propre période en tête.
- § 6 : l'ancre (`#…`) d'un lien est perdue ; un `load` ne peut pas la lire.
- § 6 : une session dont Kesh, resté ouvert, constate la fin ramène à l'accueil.
- § 6 : après une déconnexion, *Précédent* puis un rechargement retiennent la page de l'utilisateur précédent ; celui qui se connecte ensuite y arrive. Les droits et la société restent contrôlés : il n'y voit que ce qui est à lui.
- § 7 : les écritures déjà passées gardent leur libellé.
- § 4 : pendant le rechargement grisé du grand livre, le lien d'une pièce de l'ancien rapport reste actif ; suivi avant la réponse, le *Retour* mène au compte neuf avec l'avis « écriture absente ».
- § 5 : l'invite « Complétez les deux dates » peut paraître au-dessus du rapport précédent du même compte, exports actifs : ils portent sur le rapport affiché.
- § 4 : la balance âgée, une fois affichée, n'est jamais redemandée ; son état grisé n'existe donc pas.
- § 9 : un numéro cité sans mot-clé n'est pas vu.

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #1442 vient de la 119-1 ; § 6 refuse aussi un chemin résolu qui commence par `//` ; § 9 ajoute `jq` et la plage vide aux pannes.
- 2026-12-27 : validation P1 (Sonnet), 0/0/1/5, remédiée. M1 : au § 6, le manuel distingue Kesh resté ouvert (accueil) d'une page rechargée ou d'un lien ouvert (retour à la page). L1 à L5 : commentaires « au pair », règle d'extraction et requêtes du script, bouton *Générer*, un angle mort. Passe ciblée à suivre.
- 2026-12-27 : passe 2 ciblée (Opus) sur `1ef541723`, 0/0/1/2, remédiée. M1 : au § 9, le code de sortie ne compte que les listes 1 et 2 ; les issues d'une version publiée et celles que rien ne cite s'affichent sans compter, sans quoi le contrôle serait toujours rouge. L1 (déconnexion voulue au manuel) et L2 (trois commandes `gh`) : textes. Passe ciblée à suivre.
- 2026-12-27 : passe 3 ciblée (Sonnet) sur `509204ca5`, 0/0/1/1. M1 : une issue ouverte pouvait n'être dans aucune liste, défaut né de la remédiation précédente, comme celui de la passe 2. **Règle du recyclage : l'orchestrateur retient la variante la plus simple.** § 9 récrit : trois listes montrées, sans exclusion ni jugement ; codes 0 et 2 seulement ; la liste C prend aussi « Plus tard » (huit issues sur `v0.29.0..main`, dont #2200, corrigée et jamais rattachée). L1 tombe avec l'exclusion des versions publiées. Dernière passe ciblée à suivre, sur le seul § 9.
- 2026-12-27 : passe 4 ciblée (Opus) sur `b77ec0ad0`, 0/0/1/2, § 9, textes seulement. M1 : les numéros séparés par une espace sont pris aussi. L1 : reste de l'ancienne version au critère 1 de l'epic. L2 : un témoin de plus.
- 2026-12-27 : passe 5 ciblée (Haiku) sur `9a329f63e`, 0/0/0/0. **Validation terminée**, `ready-for-dev`. Tendance au-dessus de LOW : 1, 1, 1, 1, 0 ; modèles : Sonnet, Opus, Sonnet, Opus, Haiku.

- 2026-12-27 : développement (Opus 5.6), `review`. Un défaut du § 6 trouvé par l'E2E et corrigé dans la story : voir *Écarts*.
- 2026-12-27 : revue de code P1 (Sonnet, complète) sur `d87fd77ba..c98e4d854`, 0/0/0/8 ; un lot. L2 : l'échec de « Charger les 250… » reçu pendant un rechargement grisé ne s'affiche plus (rouge vu). L3 : `returnPath` refuse aussi `/api` et `/health` seuls (sept cas rouges vus). L8 : les caractères de contrôle des titres deviennent des espaces à la sortie du script (rouge vu). L6 : note de version et manuel, « pour un compte choisi ». L7 : une phrase à `docs/ci.md`. L1 et L5 : angles morts. L4 : déjà déclaré, rien. Contrôles ciblés verts : Vitest des fichiers touchés, `check`, `build`, test du script, `shellcheck-scripts.sh`, `textes_coherents`, `le_manuel`, E2E `auth` et `reports*` (49). Passe ciblée à suivre.
- 2026-12-27 : **citation erronée** : le message du commit `bfbb237ce`, déjà poussé, cite #2200, que cette story ne traite pas (la fiche ne la nomme qu'en exemple). Pas de réécriture de l'historique ; à écarter du message de squash, sans quoi `controle-milestones.sh` la compterait comme citée.
- 2026-12-27 : réunion du lot 2 (fusion dans la branche de la 119-3, détail et contrôles à sa fiche). § 3, même famille : l'échec de « Charger les 250… » reçu depuis un autre onglet ne s'affiche plus au-dessus de son rapport (`loadMoreLedger`, test vu rouge). Les contrôles antérieurs du frontend avaient tourné avec svelte 5.55.1 et vitest 4.1.3 ; ils sont rejoués ici avec les versions du fichier de verrouillage. **N'ont pas tourné** : le gate Rust complet, l'E2E complet. La passe ciblée sur `c98e4d854..1482bbb19` se joint à la revue de fusion.

## Dev Agent Record

Développé le 2026-12-27 par Opus 5.6, sur la base `d87fd77ba`. Un commit par section, le test et le manuel avec le code.

### Rouges et verts

| § | Tests rouges avant le correctif | Ce qu'ils montraient |
|---|---|---|
| 1 | 4 | une demande partait, *Générer* actif |
| 2 | 1 | la balance redemandée pendant le rechargement du bilan |
| 3 | 4, un par branche | le message au-dessus de l'autre rapport |
| 4 | 2 (grand livre, compte analytique) | « Chargement… » à la place du rapport |
| 5 | 3 | ni invite, ni message au retour |
| 6 | 2, et `return-path.test.ts` sans module | `/login` sans l'adresse ; accueil après la connexion |
| 6, chargement des Rapports | 1 | l'API appelée avant la garde de connexion |
| 7 et 8 | 3 | « non réalisé » (deux tests) ; 12.34 au lieu de 12.35 |

**Mutations.** Script : 13 jouées, 13 rouges. Frontend : 20 jouées, 19 rouges ; la vingtième (`refreshing = false` retiré des trois `finally`) a survécu, un test a été ajouté, et elle est rouge pour le grand livre et le compte analytique. Sur la balance âgée elle reste verte : l'état grisé n'y est pas atteignable. Sources restaurées, `git diff` contrôlé vide.

### Écarts à la fiche

- **§ 6, défaut trouvé par l'E2E.** Le correctif de la fiche ne suffisait pas pour les Rapports, seule page de `(app)` dont le `load` appelle l'API. SvelteKit le lance en même temps que celui du layout ; son 401 menait à `/login?reason=session_expired`, sans l'adresse. `reports/+page.ts` attend maintenant `parent()`. `api-client.ts` n'est pas touché. E2E ajoutés : une page gardée par rôle et une page sans chargement propre.
- **§ 4, balance âgée.** Une fois affichée, elle n'est jamais redemandée : pas d'état grisé à montrer. La règle commune (`markBusy`) lui est appliquée, un test établit l'absence de seconde demande, et la note de version ne la nomme plus.
- **§ 4, centrage.** L'ancien rapport restant à l'écran, revenir à une écriture déjà centrée ne la recentrait plus. La vue du grand livre se remonte à chaque réponse (`{#key ledgerResponses}`).
- **§ 5, manuel.** « Kesh le dit et ne charge rien », et non « n'affiche rien » : le rapport précédent reste à l'écran.
- **§ 9.** Le test couvre plus de pannes que la fiche (outils absents, réponses illisibles).

### Ce qui a tourné

- Rust, ciblé : `fmt`, `clippy --workspace --all-targets`, 614 tests verts (`kesh-report`, `kesh-i18n`, réévaluation, `arrondi_centime_garde`, `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, `le_manuel`, `lexique`). **Le gate Rust complet n'a pas tourné.**
- Frontend, complet, au dernier code : `check`, `lint-i18n-ownership`, Vitest 11135 verts sur 616 fichiers, `build`.
- `controle-milestones.test.sh` et `shellcheck-scripts.sh` verts.
- E2E : la suite entière a tourné une fois **avant** le dernier correctif (888 verts, 28 sautés, 8 rouges : les sept de la KF-029 et le défaut du § 6 ci-dessus). Au dernier code, les specs `auth`, `reports*`, `account-vat-default-reports` et `smoke` : 52 verts, aucun rouge. **L'E2E complet n'a pas été rejoué au dernier code.**

### Tâche 9 : l'essai réel

`v0.30.0 v0.29.0..HEAD`, sans `--pr`, en lecture : code 0 ; 27 commits, 1790 issues lues, 130 numéros cités ; liste A 74, B 65, C 16 ; aucun numéro inconnu. La sortie complète est jointe au dossier de gate, hors du dépôt.

### Tâches 10 à 12

- Aucun autre `goto` ou `location` ne suit un paramètre d'adresse ; aucun autre `round_dp(` d'un pourcentage affiché hors TVA.
- `sitesTotal` 5838 → 5836 (une invite de plus, quatre messages d'export réunis en un) ; déclarations de libellé 261 → 262 (`tabLabel`).
- Captures avant et après, données inventées, au dossier de gate : période inversée, notification d'export, grand livre et compte analytique grisés, invite, arrivée après la connexion.
