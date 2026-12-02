# Story 75-2 : Facture client — une réponse perdue ne laisse plus créer une seconde facture (#1354)

Status: drafted

*Fiche rédigée le 2026-12-02 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-75-2`, branche `story/75-2-facture-reponse-perdue`, partie de l'Epic 75 à **`36ecc85b5`** (lui-même parti de `main` à `34e48cb25`). **Tout le code cité est lu à `36ecc85b5`.** Epic : `planning-artifacts/epic-75-corrections-jeudi.md` ; **coupure jeudi 2026-12-03 au soir**, release visée : celle du vendredi 2026-12-04. **Aucune migration.** Ressources réservées : port **3752**, bases **`kesh_752`** et **`kesh_e2e_752`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e752/`.*

## Story

En tant que comptable de Kesh, quand la réponse à « Créer la facture » se perd, je veux que l'écran me dise que la facture a peut-être été créée, me mène à la liste pour le vérifier et ne laisse rien repartir avant que je l'aie fait, pour que mon second clic ne produise pas une seconde facture.

- Issue : [#1354](https://github.com/guycorbaz/kesh/issues/1354) (**P2**, `bug`). **Aucune migration, aucune règle comptable, aucun ajout d'API.** Un brouillon en double n'écrit rien aux comptes tant qu'il n'est pas validé ; il le devient dès qu'on valide les deux (`c`, sans nouvelle version de l'API).
- Modules de production touchés : **deux** (`components/invoices` — le seul fichier `InvoiceForm.svelte` — et `kesh-i18n`). Le manuel français et les tests ne comptent pas. La règle de splitting (plus de cinq) est loin d'être atteinte.

## Vérification préalable : l'issue n'est pas déjà corrigée

Faite le 2026-12-02, avant toute rédaction :

- `gh issue view 1354` : `OPEN`, étiquettes `bug`, `triage`, `P2`, aucun commentaire. `gh issue list --state all --search "facture client réponse perdue"` : aucune autre issue, ouverte ou fermée, ne couvre `createInvoice` (les voisines #1357 avoir, #1366 relevé, #1356 lot de paiement, #1404 pièce, #986 modification d'une facture fournisseur ont chacune leur story ou leur fille : 75-3, 75-4, 73-1b, 73-1c).
- `git log origin/main --grep=1354` : seul résultat sans rapport (`08e20353f`, #422). `git log --since=2026-11-19 -- InvoiceForm.svelte` : trois commits (release 0.19.1, Epic 49, release 0.20.1) ; aucun ne touche l'envoi (réordonnancement et types de lignes).
- Au code, à `36ecc85b5` : `InvoiceForm.svelte` n'importe ni `isSettlementOutcomeUnknown` ni `isUnknownOutcome` (`grep -n "unknown" InvoiceForm.svelte` : vide). **Encore présente.**
- La story 73-1b (lot de paiement et pièce), dont le motif est repris, n'est **qu'une fiche `drafted`** sur `origin/epic/73-corrections-suite` : aucun de ses codes n'existe encore. Les briques réemployées ci-dessous sont celles **déjà dans `main`**, pas celles des 73-1a/1b/1c (qui arriveront avec l'Epic 73). Aucune de leurs lignes n'est donc à dupliquer ni à attendre.

## Le motif commun — les briques qui existent déjà dans `main`

| Brique | Où | Emploi ici |
|---|---|---|
| `isSettlementOutcomeUnknown(err)` : vrai pour un délai, une coupure, 502/504, tout 5xx et toute erreur qui n'est pas une `ApiError` | `frontend/src/lib/shared/utils/unknown-outcome.ts:60-63` | **Réemployée telle quelle** pour juger le rejet de `createInvoice`. Un 4xx lisible (400, 404, 409, 422) reste l'erreur ordinaire. |
| `SupplierInvoiceNotice.svelte` : texte, lien ouvert dans un nouvel onglet, boutons | `frontend/src/lib/features/supplier-invoices/SupplierInvoiceNotice.svelte:1-39` ; déjà importé hors de son domaine par `journal-entries/JournalEntryForm.svelte` | **Réemployé tel quel** pour l'avis, sans copie. Il n'est **ni déplacé ni modifié** (la 73-1c y touche cinq lignes, sur `epic/73-corrections-suite` : tout déplacement ferait un conflit). |
| La forme « issue inconnue » d'un formulaire de création : avis + lien de vérification + bouton « J'ai vérifié, elle n'existe pas — reprendre la saisie » | `SupplierInvoiceForm.svelte:1214-1262` (état E6) et `JournalEntryForm.svelte:1435-1450` (J6) | **Même forme, mêmes `data-testid` suffixés `invoice-…`.** La table d'états à neuf valeurs de la 48-12b n'est **pas** reprise : ce formulaire n'a ni doublon confirmable ni complétion ; un seul indicateur local suffit (D2). |
| Le filtre de la liste des factures par client et son tri par création | `routes/(app)/invoices/+page.svelte:84-92` (`contactId`), `:67` (`CreatedAt`, `Desc` admis) | Le lien de vérification : `/invoices?contactId=<id>&sortBy=CreatedAt&sortDirection=Desc` (aucun code de liste à écrire). |

**Pas de clé d'idempotence durable** côté serveur : elle reste l'issue #1362 (migration), **hors de cette story**. Le serveur ne refuse pas non plus un brouillon identique (aucune unicité avant la validation) : seul l'écran peut protéger ici.

## Constats relus au code (`36ecc85b5`)

Tous dans `frontend/src/lib/components/invoices/InvoiceForm.svelte` :

- **Garde synchrone : déjà là.** `onSubmit` (l. 726) fait `if (submitting) return; submitting = true;` aux l. 738-739, avant tout `await` : le double clic ou le double Entrée dans le même tour d'événements n'envoie qu'une requête. **Ce n'est pas le défaut** : la story le fige par un test (AC1) et une mutation (M1), sans le réécrire.
- **Le défaut : la sortie du `catch`.** L'envoi est aux l. 810-846 : `createInvoice(payload)` (l. 826), `notifySuccess` + `goto` (l. 827-828) **dans le même `try`**. Le `catch` (l. 830-844) ne distingue aucune issue inconnue : une `ApiError` (504, coupure, timeout) devient `errorMsg = err.message` + `notifyError` ; toute autre erreur « Erreur inconnue ». Le `finally` (l. 845) remet `submitting = false` : le bouton « Créer la facture » (l. 1272-1277, `disabled` sans `unknownOutcome`) et la touche Entrée repartent. Le formulaire est intact, le client et les lignes aussi : le second clic **crée une seconde facture** (un second brouillon, un second numéro à la validation).
- **Mêmes rejets, sans enjeu : la modification.** `updateInvoice` (l. 819) porte la version (`version: invoice.version`, l. 818) : un renvoi après une modification déjà écrite rend `OPTIMISTIC_LOCK_CONFLICT`, que l'écran traite par la modale de conflit (l. 831-835, `reloadFromServer` l. 849-911). **Rien ne se double** : le défaut ne touche que la création. La modification reste hors périmètre (D6).
- **Le `catch` est trop large.** Il couvre aussi `notifySuccess` et `goto`. Une exception levée là, après une création réussie, se lirait « issue inconnue » et ferait croire à tort que rien n'existe : il faut **borner** le `catch` à l'appel `createInvoice` seul (D3).
- **Verrous existants à compléter.** Les gestes qui écrivent la charge sont gardés par `submitting || conflictOpen || reloading` : `removeLine` (l. 551), `moveLine` (l. 574), `actionsDeLigne` (`verrouille`, l. 1040), et le bouton d'envoi (l. 1274, sans `reloading`). Aucun ne connaît l'issue inconnue. Les autres écritures de la saisie (client, date, échéance, conditions, projet, lignes, ajout par le catalogue) sont à inventorier au développement : **l'ensemble clos des sites qui écrivent la saisie** (§ *Inventorier les sites NON RÉSOLUS* du `CLAUDE.md`), chacun gardé ou nommé angle mort.
- **Un seul site de création** : `grep -rn "createInvoice" frontend/src` ne rend que `invoices.api.ts`, `InvoiceForm.svelte` et son test. Le composant sert les pages `invoices/new` et `invoices/[id]/edit` ; les routes `supplier-invoices/*` que `grep -rl InvoiceForm` remonte importent `SupplierInvoiceForm`, un autre composant.

## Décisions

- **D1 — garde synchrone conservée.** `if (submitting) return` reste la première instruction après le contrôle du conflit. Aucun changement ; test et mutation la figent.
- **D2 — état d'issue inconnue, local au formulaire.** Un indicateur `unknownOutcome` (`$state(false)`), vrai après un rejet de **création** que `isSettlementOutcomeUnknown` juge inconnu. Il **fige** la saisie sans rien vider (champs, lignes, boutons d'ajout, déplacement et suppression de ligne, sélecteur de client et d'article), retire le bouton « Créer la facture », fait retourner `onSubmit` aussitôt (défense en profondeur, avant tout `await`), n'affiche **ni** `errorMsg` **ni** `notifyError` (l'avis suffit). « Annuler » reste actif. Il retombe à faux **seulement** par « J'ai vérifié, elle n'existe pas — reprendre la saisie » : rien n'est envoyé, la saisie est intacte. Un rejet 4xx lisible reste l'erreur ordinaire, formulaire modifiable. **Pas d'extraction** vers un module partagé : l'état n'a que deux valeurs ; les stories 75-3 (avoir) et 75-4 (relevé) copieront la forme *sans* qu'on la factorise ici ; si la duplication entre les trois écrans devient trop visible à la 75-4, c'est elle qui l'extrait.
- **D3 — `catch` borné.** `createInvoice` s'appelle dans son propre `try/catch` ; `notifySuccess` et `goto` sortent du `try`. Seul le rejet de l'appel décide de l'issue inconnue. La modification (`updateInvoice`) garde son `catch` actuel (D6).
- **D4 — l'avis et le lien.** `SupplierInvoiceNotice` réemployé, `data-testid="invoice-unknown-outcome"` : texte « La création a peut-être abouti. Vérifiez dans la liste si la facture existe avant de la saisir de nouveau. » ; lien (nouvel onglet, la saisie reste à l'écran pour comparer) « Voir les factures de ce client » vers `/invoices?contactId=<id>&sortBy=CreatedAt&sortDirection=Desc` (`data-testid="invoice-unknown-outcome-link"`) ; bouton `invoice-resume-entry` « J'ai vérifié, elle n'existe pas — reprendre la saisie ». Le client est celui **envoyé** (le dernier `selectedContact` au moment de l'envoi, non celui d'une saisie ultérieure : le formulaire est figé, la valeur est lue une fois au rejet).
- **D5 — pas de relecture automatique.** La création n'a pas d'identifiant à relire (la réponse manque) ; une recherche automatique de « la facture la plus récente de ce client » serait un appariement qui tranche seul. Le lien montre la liste à l'utilisateur, qui juge. (§ *Un appariement automatique propose, il ne crée jamais*.)
- **D6 — hors périmètre, déclaré.** (a) La **modification** d'un brouillon : le renvoi après réponse perdue rend un 409 de version, que la modale de conflit traite déjà ; rien ne se double (voir *Constats*). (b) **#1362**, la clé d'idempotence côté serveur (migration). (c) **#1357** (avoir, story 75-3) et **#1366** (relevé, story 75-4), qui reprendront cette forme. (d) La **facture fournisseur** (73-1a/1c, Epic 73). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici.
- **D7 — le manuel.** Chaque règle visible s'écrit au manuel, dans la même story (§ *Le manuel*).

## Critères d'acceptation

1. **AC1 (garde).** Deux soumissions du formulaire dans le même tour d'événements n'appellent `createInvoice` qu'une fois.
2. **AC2 (issue inconnue).** Un rejet de `createInvoice` par un délai (`TIMEOUT`), une coupure (`NETWORK_ERROR`), un 502, un 503, un 504 ou une erreur qui n'est pas une `ApiError` fige le formulaire : avis, lien et bouton de reprise visibles ; bouton « Créer la facture » absent ; **aucun** `errorMsg`, **aucun** `notifyError`. Entrée dans un champ n'envoie rien (`createInvoice` n'est pas rappelé).
3. **AC3 (lien).** Le lien de l'avis pointe vers `/invoices?contactId=<id du client envoyé>&sortBy=CreatedAt&sortDirection=Desc`, s'ouvre dans un nouvel onglet (`target="_blank" rel="noopener"`).
4. **AC4 (reprise).** « J'ai vérifié, elle n'existe pas — reprendre la saisie » lève le gel sans rien envoyer ni vider : client, date, échéance, conditions, projet et **toutes** les lignes (types, comptes, prix) sont intacts ; le bouton « Créer la facture » revient ; un clic suivant envoie une seule création.
5. **AC5 (refus ordinaire).** Un 400, 404, 409 (hors modification) ou 422 reste l'erreur ordinaire : message affiché, formulaire modifiable, aucun avis d'issue inconnue.
6. **AC6 (`catch` borné).** Une exception levée par `notifySuccess` ou `goto` **après** une création réussie n'affiche pas l'avis d'issue inconnue ; `createInvoice` n'est pas rappelé.
7. **AC7 (modification inchangée).** À la modification, un rejet 5xx ou un délai garde le comportement actuel (message d'erreur, pas d'avis) ; un 409 de version ouvre toujours la modale de conflit.
8. **AC8 (gel complet).** Gelé, aucun geste n'écrit la saisie : l'ensemble clos des sites qui écrivent la saisie (inventorié au développement, joint au Dev Agent Record) est garde ou angle mort nommé ; un test ligne par ligne (ajout libre, par le catalogue, commentaire, déplacement, suppression, choix du client) le prouve.
9. **AC9 (textes).** Les trois textes neufs existent dans les **quatre locales** (FR, DE, IT, EN), sans clé orpheline ni repli littéral manquant (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`, `i18n-un-repli-par-cle.test.ts`, compteurs `sitesTotal` et `CLES_RELEVEES` recomptés par les gardes).
10. **AC10 (recette visuelle).** Captures jointes (§ ci-dessous).
11. **AC11 (manuel et notes).** Manuel français et notes de version à jour (§ ci-dessous).

## Tests — un test rouge, puis les mutations

Les tests s'écrivent **avant** le correctif et **rougissent sur `36ecc85b5`** (journal de chaque rouge dans `e752/`).

| Test | AC | Rouge parce que… |
|---|---|---|
| `InvoiceForm.test.ts` (existant, étendu) — « deux `submit` synchrones : un seul `createInvoice` » | AC1 | **vert dès le départ** : il fige la garde ; la mutation M1 le fait rougir |
| « issue inconnue (504, TIMEOUT, NETWORK_ERROR, 503, erreur brute) : avis, lien, reprise, bouton absent, ni `errorMsg` ni `notifyError` » (table de cas) | AC2, AC3 | `catch` l. 830-844 : le message du serveur s'affiche, le bouton revient |
| « gelé : Entrée dans un champ ne rappelle pas `createInvoice` » | AC2 | `submitting` repasse à faux (l. 845) |
| « reprise : saisie intacte, un seul envoi ensuite » | AC4 | l'état n'existe pas |
| « 400 / 422 : erreur ordinaire, pas d'avis » | AC5 | vert dès le départ (fige le comportement) |
| « `goto` lève après création réussie : pas d'avis » | AC6 | `goto` est dans le `try` (l. 828) |
| « modification : 504 garde le message ; 409 ouvre la modale » | AC7 | vert dès le départ (fige) |
| « gelé : ajout, catalogue, commentaire, déplacement, suppression, choix du client sans effet » | AC8 | seuls `removeLine`/`moveLine` ignorent `conflictOpen`, aucun ne connaît `unknownOutcome` |
| E2E `invoice-create-lost-reply.spec.ts` (un parcours) : la requête part au serveur (`route.fetch()`), la réponse est jetée (`route.abort()`) ; l'avis paraît ; la liste (lien) montre **une** facture ; « J'ai vérifié, elle existe » : le brouillon est quitté sans second envoi | AC2, AC3 | l'avis n'existe pas |

**Mutations** (chacune doit être **tuée** ; journal `e752/mut/`, fichier **touché après restauration** — binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `onSubmit` : retire `if (submitting) return` | AC1 |
| M2 | le `catch` ne passe plus par `isSettlementOutcomeUnknown` (retour à `errorMsg`) | AC2 |
| M3 | `onSubmit` ne retourne plus sur `unknownOutcome` | AC2 (Entrée) |
| M4 | `notifySuccess`/`goto` rentrent dans le `try` | AC6 |
| M5 | le bouton de reprise vide la saisie (ou renvoie) | AC4 |
| M6 | le lien perd `contactId` | AC3 |
| M7 | `removeLine` ignore `unknownOutcome` | AC8 |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** sur tout le dépôt, **jetons** compris : `createInvoice\(` (un seul site de création), `if \(submitting\) return`, `isSettlementOutcomeUnknown` (aucun site neuf non voulu).

## Tâches et modules

Deux modules de production (`components/invoices`, `kesh-i18n`).

1. Tests rouges AC1-AC8 (Vitest) ; journal des rouges.
2. `InvoiceForm.svelte` : `unknownOutcome`, `catch` borné autour de `createInvoice`, gel (`removeLine`, `moveLine`, `actionsDeLigne`, bouton d'envoi, champs de la saisie, `onSubmit`), avis réemployé, `resumeEntry()`. Inventaire des sites qui écrivent la saisie (AC8).
3. `kesh-i18n` ×4 : `invoices-unknown-outcome-create`, `invoices-unknown-outcome-create-link`, `invoices-resume-entry-create` (clés libres à `36ecc85b5` : `grep -n "^invoices-unknown\|^invoices-resume"` vide) ; retrait des replis de texte en dur si la garde les exige. Compteurs `i18n-keys.test.ts`, `i18n-un-repli-par-cle.test.ts`, `i18n-libelle-en-dur.test.ts` recomptés par les gardes, non à la main.
4. E2E `frontend/tests/e2e/invoice-create-lost-reply.spec.ts`.
5. Manuel français et notes de version. `README.md` : Feuille de route, rien à changer tant que l'Epic 75 n'est pas clos (à vérifier au développement).

Règles des migrations (P1 à P8) : sans objet, **aucune migration**.

## Recette visuelle (AC10)

Contrôles visibles touchés : l'avis, son lien, le bouton de reprise, le bouton « Créer la facture » retiré et la saisie grisée. Captures, thème clair, base de démonstration **jetable** `kesh_e2e_752` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e752/captures/` : (1) formulaire rempli avant l'envoi ; (2) avis d'issue inconnue, saisie grisée, bouton « Créer la facture » absent ; (3) la liste ouverte par le lien (une seule facture du client) ; (4) après « J'ai vérifié… » : saisie intacte, bouton revenu ; (5) refus ordinaire (422) : message, aucun avis. La réponse perdue se provoque par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu). Captures jointes au Dev Agent Record et au prompt de la revue.

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit l'écran ; il se met à jour **dans la même story** (`.tex` seul, PDF non commités). **Chaque règle visible s'y écrit** :

- `\subsection{Création d'une facture}` (l. 1724) : un paragraphe après la liste des champs (ou à la suite du bouton) — « Si la réponse du serveur ne revient pas (coupure, délai dépassé, panne) au moment de créer la facture, Kesh ne sait pas si elle a été enregistrée : l'écran se fige, **sans rien vider**, et un avis vous invite à ouvrir la liste des factures du client (lien dans un nouvel onglet) pour vérifier. Si la facture y est, ne la saisissez pas de nouveau ; sinon, \emph{J'ai vérifié, elle n'existe pas --- reprendre la saisie} rend le formulaire, tel que vous l'avez rempli. Un refus que Kesh explique (champ manquant, taux refusé) n'est pas cela : le message s'affiche et le formulaire reste modifiable. » Même forme d'avis que pour une facture fournisseur et une écriture : y renvoyer s'il existe un renvoi stable (`\S\ref{…}` à chercher, sinon aucun).
- Recontrôle du manuel contre le code, **PDF compris**, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige les axes exercés et non exercés déclarés.
- Capture : `facture-nouvelle.png` du manuel porte un `TODO` ; aucune capture neuve n'est exigée au manuel.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Facture client : après une réponse perdue à « Créer la facture », l'écran se fige, avertit que la facture a peut-être été créée et mène à la liste des factures du client pour le vérifier ; le second clic ne crée plus de seconde facture (#1354). » **Aucune migration, aucune rupture d'API.**

## Ressources réservées

- Port du backend de test : **3752** ; bases : **`kesh_752`** (gate), **`kesh_e2e_752`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e752/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md`).
- Gates : **ciblé** entre les passes (Vitest du fichier `InvoiceForm.test.ts` ; `lint-i18n-ownership`), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` locale installée). **Le story file n'affirme que ce qui a tourné.**
- Aucun fichier Rust ne change, sauf les catalogues `.ftl` : les tests Rust ne sont lancés que par le gate complet.

## Change Log

- 2026-12-02 — fiche rédigée (Sonnet 5.5), `drafted`. Constats relus à `36ecc85b5` ; l'issue est encore présente ; la garde synchrone existe déjà (l. 738-739) et n'est que figée ; le défaut est la sortie du `catch` (l. 830-844). Motif retenu : celui de la 48-12b réemployé sans mécanisme neuf (`isSettlementOutcomeUnknown`, `SupplierInvoiceNotice`, forme E6/J6). Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
