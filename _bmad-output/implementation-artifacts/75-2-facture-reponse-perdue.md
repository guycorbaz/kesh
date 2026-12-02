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
| `isSettlementOutcomeUnknown(err)` : vrai pour un délai, une coupure, 502/504, tout 5xx et toute erreur qui n'est pas une `ApiError` | `frontend/src/lib/shared/utils/unknown-outcome.ts:70-73` (son doc-comment, l. 39-69, énumère ses emplois : **ne pas** l'enrichir ici, les 75-3 et 75-4 le toucheraient en même temps) | **Réemployée telle quelle** pour juger le rejet de `createInvoice`. Un 4xx lisible (400, 404, 409, 422) reste l'erreur ordinaire. |
| `SupplierInvoiceNotice.svelte` : texte, lien ouvert dans un nouvel onglet, boutons | `frontend/src/lib/features/supplier-invoices/SupplierInvoiceNotice.svelte:1-39` ; déjà importé hors de son domaine par `journal-entries/JournalEntryForm.svelte` | **Réemployé tel quel** pour l'avis, sans copie. Il n'est **ni déplacé ni modifié** (la 73-1c y touche cinq lignes, sur `epic/73-corrections-suite` : tout déplacement ferait un conflit). |
| La forme « issue inconnue » d'un formulaire de création : avis + lien de vérification + bouton « J'ai vérifié, elle n'existe pas — reprendre la saisie » | `SupplierInvoiceForm.svelte:1214-1262` (état E6) et `JournalEntryForm.svelte:1435-1450` (J6) | **Même forme, mêmes `data-testid` suffixés `invoice-…`.** La table d'états à neuf valeurs de la 48-12b n'est **pas** reprise : ce formulaire n'a ni doublon confirmable ni complétion ; un seul indicateur local suffit (D2). |
| Le filtre de la liste des factures par client et son tri par création | `routes/(app)/invoices/+page.svelte:84-92` (`contactId`), `:66` (`CreatedAt` dans `VALID_SORT_BY`), `:99-102` (`Desc` admis, et défaut) ; serveur : `InvoiceSortBy::CreatedAt` → `i.created_at` (`kesh-db/src/repositories/invoices.rs:163,174`), filtre `contact_id` (`:392`) | Le lien de vérification : `/invoices?contactId=<id>&sortBy=CreatedAt&sortDirection=Desc` (aucun code de liste à écrire). |

**Pas de clé d'idempotence durable** côté serveur : elle reste l'issue #1362 (migration), **hors de cette story**. Le serveur ne refuse pas non plus un brouillon identique (aucune unicité avant la validation) : seul l'écran peut protéger ici.

## Constats relus au code (`36ecc85b5`)

Tous dans `frontend/src/lib/components/invoices/InvoiceForm.svelte` :

- **Garde synchrone : déjà là.** `onSubmit` (l. 726) fait `if (submitting) return; submitting = true;` aux l. 738-739, avant tout `await` : le double clic ou le double Entrée dans le même tour d'événements n'envoie qu'une requête. **Ce n'est pas le défaut** : la story le fige par un test (AC1) et une mutation (M1), sans le réécrire.
- **Le défaut : la sortie du `catch`.** L'envoi est aux l. 810-846 : `createInvoice(payload)` (l. 826), `notifySuccess` + `goto` (l. 827-828) **dans le même `try`**. Le `catch` (l. 830-844) ne distingue aucune issue inconnue : une `ApiError` (504, coupure, timeout) devient `errorMsg = err.message` + `notifyError` ; toute autre erreur « Erreur inconnue ». Le `finally` (l. 845) remet `submitting = false` : le bouton « Créer la facture » (l. 1272-1277, `disabled` sans `unknownOutcome`) et la touche Entrée repartent. Le formulaire est intact, le client et les lignes aussi : le second clic **crée une seconde facture** (un second brouillon, un second numéro à la validation).
- **Mêmes rejets, sans enjeu : la modification.** `updateInvoice` (l. 819) porte la version (`version: invoice.version`, l. 818) : un renvoi après une modification déjà écrite rend `OPTIMISTIC_LOCK_CONFLICT`, que l'écran traite par la modale de conflit (l. 831-835, `reloadFromServer` l. 849-911). **Rien ne se double** : le défaut ne touche que la création. La modification reste hors périmètre (D6).
- **Le `catch` est trop large.** Il couvre aussi `notifySuccess` et `goto`. Une exception levée là, après une création réussie, se lirait « issue inconnue » et ferait croire à tort que rien n'existe : il faut **borner** le `catch` à l'appel `createInvoice` seul (D3).
- **Une seconde fenêtre, après le succès** (validation P1, V1-1). Le `finally` (l. 845) remet `submitting = false` **aussi après une création réussie**, alors que `goto` (l. 828, non attendu) n'a pas encore quitté la page : tant que le morceau de la route `/invoices/[id]` se charge, le formulaire est à l'écran et « Créer la facture » de nouveau actif. Un second clic dans cette fenêtre crée une seconde facture — même symptôme que #1354, sans aucune réponse perdue. D3 la ferme.
- **Le client peut changer pendant l'envoi** (V1-3). Rien ne fige le `ContactPicker` pendant `submitting` : un client choisi pendant que la requête est en vol remplace `selectedContact`. Lire `selectedContact` **au rejet** peut donc donner un autre client que celui envoyé : le lien de vérification doit lire `payload.contactId` (D4).
- **Verrous existants à compléter.** Les gestes qui écrivent la charge sont gardés par `submitting || conflictOpen || reloading` : `removeLine` (l. 551), `moveLine` (l. 574), `actionsDeLigne` (`verrouille`, l. 1040), et le bouton d'envoi (l. 1274, sans `reloading`). Aucun ne connaît l'issue inconnue. Les autres écritures de la saisie (client, date, échéance, conditions, projet, lignes, ajout par le catalogue) sont à inventorier au développement : **l'ensemble clos des sites qui écrivent la saisie** (§ *Inventorier les sites NON RÉSOLUS* du `CLAUDE.md`), chacun gardé ou nommé angle mort.
- **Un seul site de création** : `grep -rn "createInvoice" frontend/src` ne rend que `invoices.api.ts`, `InvoiceForm.svelte` et son test. Le composant sert les pages `invoices/new` et `invoices/[id]/edit` ; les routes `supplier-invoices/*` que `grep -rl InvoiceForm` remonte importent `SupplierInvoiceForm`, un autre composant.

## Décisions

- **D1 — garde synchrone conservée.** `if (submitting) return` reste la première instruction après le contrôle du conflit. Aucun changement ; test et mutation la figent.
- **D2 — état d'issue inconnue, local au formulaire.** Un indicateur `unknownOutcome` (`$state(false)`), vrai après un rejet de **création** que `isSettlementOutcomeUnknown` juge inconnu. Il **fige** la saisie sans rien vider (champs, lignes, boutons d'ajout, déplacement et suppression de ligne, sélecteur de client et d'article), retire le bouton « Créer la facture », fait retourner `onSubmit` aussitôt (défense en profondeur, avant tout `await`), n'affiche **ni** `errorMsg` **ni** `notifyError` (l'avis suffit). « Annuler » reste actif. Il retombe à faux **seulement** par « J'ai vérifié, elle n'existe pas — reprendre la saisie » : rien n'est envoyé, la saisie est intacte. Un rejet 4xx lisible reste l'erreur ordinaire, formulaire modifiable. **Moyen du gel** (suggestion, non imposée) : un `<fieldset disabled={unknownOutcome}>` autour des champs et des lignes, comme `JournalEntryForm.svelte` — il désactive d'un coup les `input`, `select` et `button` natifs, y compris ceux que rendent `ContactPicker` et `AccountAutocomplete` ; l'avis, son bouton de reprise et « Annuler » restent **hors** du `fieldset`. Les fonctions (`removeLine`, `moveLine`, ajouts, `onContactSelect`, `onProductSelect`) gardent leur propre garde (défense en profondeur, AC8). **Pas d'extraction** vers un module partagé : l'état n'a que deux valeurs, et ce que chaque écran garde en propre (textes, lien, contrôles à figer) lui est spécifique. Les 75-3 (avoir : relecture de la facture, état à trois valeurs) et 75-4 (relevé : relecture) suivent des formes différentes ; aucune des trois ne crée de helper commun, et aucune n'attend l'autre.
- **D3 — `catch` borné.** `createInvoice` s'appelle dans son propre `try/catch` ; `notifySuccess` et `goto` sortent du `try`. Seul le rejet de l'appel décide de l'issue inconnue. **Après une création réussie, l'envoi reste fermé** (V1-1) : `submitting` n'est **pas** remis à faux (ou un indicateur `created` le tient), que `notifySuccess` et `goto` réussissent ou lèvent ; le formulaire n'offre plus « Créer la facture » jusqu'au départ de la page. Le `finally` ne remet `submitting` à faux que sur un rejet. La modification (`updateInvoice`) garde son `catch` actuel (D6).
- **D4 — l'avis et le lien.** `SupplierInvoiceNotice` réemployé, `data-testid="invoice-unknown-outcome"` : texte « La création a peut-être abouti. Vérifiez dans la liste si la facture existe avant de la saisir de nouveau. » ; lien (nouvel onglet, la saisie reste à l'écran pour comparer) « Voir les factures de ce client » vers `/invoices?contactId=<id>&sortBy=CreatedAt&sortDirection=Desc` (`data-testid="invoice-unknown-outcome-link"`) ; bouton `invoice-resume-entry` « J'ai vérifié, elle n'existe pas — reprendre la saisie ». Le client est celui **envoyé** : `payload.contactId`, retenu au rejet (V1-3), **jamais** `selectedContact` relu à ce moment (il a pu changer pendant que la requête était en vol). Clés i18n : préfixe **`invoice-form-`**, celui des clés voisines du formulaire (`invoice-form-*`, `invoice-line-*`), non `invoices-` (V1-L3) : `invoice-form-unknown-outcome`, `invoice-form-unknown-outcome-link`, `invoice-form-resume-entry`. `lint-i18n-ownership` ne lit que `src/lib/features/` : il **ne garde pas** ce fichier (`components/invoices`) ; les gardes qui comptent ici sont `i18n-keys.test.ts` et `i18n-un-repli-par-cle.test.ts`.
- **D5 — pas de relecture automatique.** La création n'a pas d'identifiant à relire (la réponse manque) ; une recherche automatique de « la facture la plus récente de ce client » serait un appariement qui tranche seul. Le lien montre la liste à l'utilisateur, qui juge. (§ *Un appariement automatique propose, il ne crée jamais*.)
- **D6 — hors périmètre, déclaré.** (a) La **modification** d'un brouillon : le renvoi après réponse perdue rend un 409 de version, que la modale de conflit traite déjà ; rien ne se double (voir *Constats*). **Mais le défaut d'affichage reste, et il se trace** (V1-5) : une modification écrite dont la réponse se perd est annoncée **en échec** (`errorMsg` = message du 504) ; le second clic ouvre la modale « Cette facture a été modifiée ailleurs depuis votre ouverture… vos modifications locales non enregistrées seront perdues » (l. 1301-1303), fausse sur les deux points : c'est l'utilisateur lui-même qui l'a modifiée, et ses modifications **sont** enregistrées. C'est un P2 (« opération enregistrée mais annoncée en échec »), jumeau de #986 (facture fournisseur). Aucune issue ne le couvre (`gh issue list --state all --search "facture modification réponse perdue conflit"` : seules #986 et #1821, sans rapport). **L'orchestrateur l'ouvre** avant le développement (titre proposé : « Modification d'une facture client : après une réponse perdue, l'échec et le 409 annoncent comme perdue une modification enregistrée », `bug`, `P2`) et la cite ici ; le manuel en dit la limite (§ *Le manuel*). (b) **#1362**, la clé d'idempotence côté serveur (migration). (c) **#1357** (avoir, story 75-3) et **#1366** (relevé, story 75-4), qui reprendront cette forme. (d) La **facture fournisseur** (73-1a/1c, Epic 73). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici.
- **D7 — le manuel.** Chaque règle visible s'écrit au manuel, dans la même story (§ *Le manuel*).

## Critères d'acceptation

1. **AC1 (garde).** Deux soumissions du formulaire dans le même tour d'événements n'appellent `createInvoice` qu'une fois.
2. **AC2 (issue inconnue).** Un rejet de `createInvoice` par un délai (`TIMEOUT`), une coupure (`NETWORK_ERROR`), un 500, un 502, un 503, un 504 (tout 5xx, comme le prédicat) ou une erreur qui n'est pas une `ApiError` fige le formulaire : avis, lien et bouton de reprise visibles ; bouton « Créer la facture » absent ; **aucun** `errorMsg`, **aucun** `notifyError`. Un événement `submit` sur le formulaire gelé (ce qu'Entrée produirait) n'appelle pas `createInvoice`.
3. **AC3 (lien).** Le lien de l'avis pointe vers `/invoices?contactId=<payload.contactId>&sortBy=CreatedAt&sortDirection=Desc` — le client **envoyé**, même si un autre a été choisi pendant que la requête était en vol —, s'ouvre dans un nouvel onglet (`target="_blank" rel="noopener"`).
4. **AC4 (reprise).** « J'ai vérifié, elle n'existe pas — reprendre la saisie » lève le gel sans rien envoyer ni vider : client, date, échéance, conditions, projet et **toutes** les lignes (types, comptes, prix) sont intacts ; le bouton « Créer la facture » revient ; un clic suivant envoie une seule création.
5. **AC5 (refus ordinaire).** Un 400, 404, 409 (hors modification) ou 422 reste l'erreur ordinaire : message affiché, formulaire modifiable, aucun avis d'issue inconnue.
6. **AC6 (`catch` borné, envoi fermé après succès).** Après une création réussie, « Créer la facture » reste inactif ou absent et un nouvel événement `submit` n'appelle pas `createInvoice` — que `notifySuccess` et `goto` réussissent ou lèvent. Une exception levée par l'un d'eux n'affiche pas l'avis d'issue inconnue.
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
| « issue inconnue (500, 502, 503, 504, TIMEOUT, NETWORK_ERROR, erreur brute) : avis, lien, reprise, bouton absent, ni `errorMsg` ni `notifyError` » (table de cas) | AC2, AC3 | `catch` l. 830-844 : le message du serveur s'affiche, le bouton revient |
| « lien : client changé pendant l'envoi → `contactId` du client envoyé » | AC3 | l'avis n'existe pas |
| « gelé : `fireEvent.submit(form)` ne rappelle pas `createInvoice` » — **par l'événement `submit` sur le formulaire**, jamais par une frappe d'Entrée (V1-2 : le bouton d'envoi retiré, jsdom ne soumet rien sur Entrée ; le test passerait sous M3 et la mutation survivrait) | AC2 | `submitting` repasse à faux (l. 845) |
| « succès puis second `submit` : un seul `createInvoice` ; bouton inactif » ; « `goto` lève après création réussie : pas d'avis, pas de second envoi » | AC6 | le `finally` (l. 845) rouvre l'envoi ; `goto` est dans le `try` (l. 828) |
| « reprise : saisie intacte, un seul envoi ensuite » | AC4 | l'état n'existe pas |
| « 400 / 422 : erreur ordinaire, pas d'avis » | AC5 | vert dès le départ (fige le comportement) |
| « modification : 504 garde le message ; 409 ouvre la modale » | AC7 | vert dès le départ (fige) |
| « gelé : ajout, catalogue, commentaire, déplacement, suppression, choix du client sans effet » | AC8 | seuls `removeLine`/`moveLine` ignorent `conflictOpen`, aucun ne connaît `unknownOutcome` |
| E2E `invoice-create-unknown-outcome.spec.ts` (un parcours ; nom aligné sur `journal-entry-unknown-outcome.spec.ts` et `supplier-invoice-unknown-outcome.spec.ts`, gabarit de ce dernier) : seule la requête `POST /api/v1/invoices` est interceptée (le `GET` des réglages qui la précède passe) ; elle part au serveur (`route.fetch()`), la réponse est jetée (`route.abort()`) ; l'avis paraît ; le lien s'ouvre dans un nouvel onglet (`context.waitForEvent('page')`) et la liste montre **une** facture du client ; « Annuler » quitte le formulaire (aucun bouton « elle existe » : V1-6) ; la liste des factures du client en compte toujours **une** | AC2, AC3 | l'avis n'existe pas |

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
| M8 | `submitting = false` remis après une création réussie (retour au `finally` actuel) | AC6 (second `submit` après succès) |
| M9 | le lien lit `selectedContact` au rejet au lieu de `payload.contactId` | AC3 (client changé pendant l'envoi) |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** sur tout le dépôt, **jetons** compris : `createInvoice\(` (un seul site de création), `if \(submitting\) return`, `isSettlementOutcomeUnknown` (aucun site neuf non voulu).

## Tâches et modules

Deux modules de production (`components/invoices`, `kesh-i18n`).

1. Tests rouges AC1-AC8 (Vitest) ; journal des rouges.
2. `InvoiceForm.svelte` : `unknownOutcome`, `catch` borné autour de `createInvoice`, gel (`removeLine`, `moveLine`, `actionsDeLigne`, bouton d'envoi, champs de la saisie, `onSubmit`), avis réemployé, `resumeEntry()`. Inventaire des sites qui écrivent la saisie (AC8).
3. `kesh-i18n` ×4 : `invoice-form-unknown-outcome`, `invoice-form-unknown-outcome-link`, `invoice-form-resume-entry` (préfixe des clés voisines, D4 ; clés libres à `36ecc85b5` : `grep -n "^invoice-form-unknown\|^invoice-form-resume" crates/kesh-i18n/locales/*/messages.ftl` vide) ; retrait des replis de texte en dur si la garde les exige. Compteurs `i18n-keys.test.ts`, `i18n-un-repli-par-cle.test.ts`, `i18n-libelle-en-dur.test.ts` recomptés par les gardes, non à la main.
4. E2E `frontend/tests/e2e/invoice-create-unknown-outcome.spec.ts`.
5. Manuel français et notes de version. `README.md` : Feuille de route, rien à changer tant que l'Epic 75 n'est pas clos (à vérifier au développement).

Règles des migrations (P1 à P8) : sans objet, **aucune migration**.

## Recette visuelle (AC10)

Contrôles visibles touchés : l'avis, son lien, le bouton de reprise, le bouton « Créer la facture » retiré et la saisie grisée. Captures, thème clair, base de démonstration **jetable** `kesh_e2e_752` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e752/captures/` : (1) formulaire rempli avant l'envoi ; (2) avis d'issue inconnue, saisie grisée, bouton « Créer la facture » absent ; (3) la liste ouverte par le lien (une seule facture du client) ; (4) après « J'ai vérifié… » : saisie intacte, bouton revenu ; (5) refus ordinaire (422) : message, aucun avis. La réponse perdue se provoque par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu). Captures jointes au Dev Agent Record et au prompt de la revue.

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit l'écran ; il se met à jour **dans la même story** (`.tex` seul, PDF non commités). **Chaque règle visible s'y écrit** :

- `\subsection{Création d'une facture}` (l. 1724) : un paragraphe `\textbf{Si la réponse se perd.}` après la liste des champs et la phrase sur le compte bancaire (l. 1740), sur le modèle des sections voisines (écriture l. 805-813, facture fournisseur l. 2733-2747). **Chaque règle visible** (V1-4) : (1) la coupure, le délai dépassé ou la panne du serveur au moment de **créer** la facture ; (2) la saisie **se fige, sans rien vider**, et \emph{Créer la facture} **disparaît** ; \emph{Entrée} ne fait plus rien ; (3) l'avis dit que la création a **peut-être abouti** ; son lien ouvre, **dans un nouvel onglet**, la liste des factures **du client envoyé**, la plus récemment créée en tête (un brouillon n'a pas encore de numéro) ; (4) si la facture y est, \emph{Annuler} quitte le formulaire sans rien envoyer ; (5) sinon, \emph{J'ai vérifié, elle n'existe pas --- reprendre la saisie} rend la saisie modifiable, **sans rien envoyer** ; (6) **à la différence d'une facture fournisseur ou d'une écriture, Kesh ne reconnaît pas un doublon de facture client** : reprendre la saisie sans avoir vérifié, puis créer, **fait une seconde facture** ; (7) un refus que Kesh explique (champ manquant, taux refusé) n'est pas cela : le message s'affiche et le formulaire reste modifiable ; (8) **limite** : à la **modification** d'un brouillon, une réponse perdue s'annonce encore comme un échec, et un nouvel enregistrement ouvre l'avis de conflit de version ; rechargez la facture pour voir ce qui est enregistré (issue de D6 (a)). Renvoi : la facture fournisseur porte la même forme d'avis, `\S\ref{sec:regler-facture-fournisseur}` (label existant, l. 2694) ; l'écriture n'a pas de label stable à cet endroit : pas de renvoi.
- Le manuel de la 75-3 (avoir) écrit dans `\subsection{Avoirs et notes de crédit}` (l. 2211) : autre section du même fichier, pas de conflit de texte attendu ; l'intégration relit le diff combiné.
- Recontrôle du manuel contre le code, **PDF compris**, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige les axes exercés et non exercés déclarés.
- Capture : `facture-nouvelle.png` du manuel porte un `TODO` ; aucune capture neuve n'est exigée au manuel.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Facture client : après une réponse perdue à « Créer la facture », l'écran se fige, avertit que la facture a peut-être été créée et mène à la liste des factures du client pour le vérifier ; le second clic ne crée plus de seconde facture (#1354). » **Aucune migration, aucune rupture d'API.**

## Ressources réservées

- Port du backend de test : **3752** ; bases : **`kesh_752`** (gate), **`kesh_e2e_752`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e752/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md`).
- Gates : **ciblé** entre les passes (Vitest du fichier `InvoiceForm.test.ts` ; `lint-i18n-ownership`), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` locale installée). **Le story file n'affirme que ce qui a tourné.**
- Aucun fichier Rust ne change, sauf les catalogues `.ftl` : les tests Rust ne sont lancés que par le gate complet.

## Validation P1

*Passe 1 complète, 2026-12-02, Opus 5.5, contexte frais (auteur de la fiche : Sonnet 5.5). Code relu à `116e570b6` (= `36ecc85b5` pour tout fichier de code).*

**Décompte : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 6 LOW** (12 findings), tous remédiés dans la fiche ; aucun faux positif écarté.

| # | Sév. | Constat (lu au code) | Remède |
|---|---|---|---|
| V1-1 | MEDIUM | Le `finally` (l. 845) remet `submitting = false` **après une création réussie**, `goto` (l. 828) n'étant pas attendu : « Créer la facture » se rouvre pendant le chargement de `/invoices/[id]` (pas de `+page.ts`, mais un morceau de route à charger), et un second clic crée une seconde facture. La fiche gardait ce `finally` ; AC6 disait « `createInvoice` n'est pas rappelé » sans dire par quoi. | *Constats*, D3, AC6, test, M8 |
| V1-2 | MEDIUM | Le test « Entrée dans un champ » : bouton d'envoi retiré et formulaire à plusieurs champs, l'envoi implicite n'a pas lieu (jsdom n'en simule aucun) : le test passerait sous M3, qui survivrait. | AC2, test par `fireEvent.submit(form)` |
| V1-3 | MEDIUM | D4 se contredisait (« le client envoyé… lu une fois au rejet ») : rien ne fige `ContactPicker` pendant l'envoi, `selectedContact` peut avoir changé. Le lien mènerait à la liste d'un autre client, l'utilisateur n'y verrait rien et reprendrait : le défaut lui-même. | *Constats*, D4, AC3, test, M9 |
| V1-4 | MEDIUM | Manuel : manquaient des règles visibles — « Créer la facture » disparaît, Entrée inerte, « Annuler » pour quitter, et surtout **aucun contrôle de doublon** pour une facture client (à la différence de la facture fournisseur et de l'écriture, que le manuel dit protégées) ; la limite de la modification ; le renvoi « à chercher » existe (`sec:regler-facture-fournisseur`, l. 2694). | § *Le manuel* |
| V1-5 | MEDIUM | D6 (a) : la modification après réponse perdue n'est pas doublée, mais elle est **annoncée en échec**, puis la modale (l. 1301-1303) dit « modifiée ailleurs… vos modifications seront perdues », faux sur les deux points. C'est un P2, jumeau de #986, qu'aucune issue ne couvre : « on trace toujours ». | D6 (a) : issue à ouvrir par l'orchestrateur ; limite au manuel |
| V1-6 | MEDIUM | L'E2E faisait cliquer « J'ai vérifié, elle existe », bouton qu'aucune décision ne crée (D4 n'en a qu'un : la reprise). | E2E : « Annuler » ; interception du seul `POST` |
| V1-L1 | LOW | Références dérivées : `unknown-outcome.ts:60-63` → `:70-73` ; `invoices/+page.svelte:67` → `:66`. | brique |
| V1-L2 | LOW | AC2 omettait le 500, que le prédicat range dans l'issue inconnue (tout 5xx). | AC2, table |
| V1-L3 | LOW | Préfixe `invoices-` au lieu de `invoice-form-` (clés voisines) ; `lint-i18n-ownership` ne lit que `src/lib/features/`, il ne garde pas ce fichier. | D4, tâche 3 |
| V1-L4 | LOW | Nom de l'E2E hors de la convention `*-unknown-outcome.spec.ts`. | E2E, tâche 4 |
| V1-L5 | LOW | D2 confiait l'extraction à la 75-4, dont la fiche (`47efb566a`) n'en prévoit aucune ; la 75-3 attend un helper de la 75-2 qui n'en livre pas. Aucune n'extrait : phrase retirée. `SupplierInvoiceNotice` servira six écrans de quatre domaines (fournisseur ×2, écritures ×2, facture client, relevé) : son déplacement vers `shared/` sort du périmètre (conflit avec la 73-1c) — **issue à ouvrir par l'orchestrateur**, après l'entrée de l'Epic 73 (`gh issue list --state all --search SupplierInvoiceNotice` : aucune). | D2 |
| V1-L6 | LOW | Moyen du gel non dit : un `fieldset disabled`, comme `JournalEntryForm`, ferme d'un coup les champs natifs et ceux des sélecteurs. | D2 (suggestion) |

**Duplication avec la 75-3 (et la 75-4).** Relue sur `story/75-3-avoir-reponse-perdue` (`df5cb40ce`) et `story/75-4-releve-manuel-reponse-perdue` (`47efb566a`). Mécanismes différents : la 75-2 fige un formulaire de création sans identifiant à relire ; la 75-3 relit la facture (`verify/blocked`, calqué sur le règlement) ; la 75-4 relit la liste des relevés. Ce qui est commun (`isSettlementOutcomeUnknown`, `SupplierInvoiceNotice`) est **déjà** partagé et réemployé tel quel par les trois ; ce qui reste à chacune est propre à son écran. **Aucune duplication à factoriser.** Recoupements de fichiers : catalogues `.ftl` (préfixes distincts : `invoice-form-`, `credit-notes-`, `bank-import-` ; conflit d'insertion possible, résolu en gardant les deux côtés), `user-manual.tex` (sections distinctes, l. 1724 / 2211 / relevé), doc-comment de `unknown-outcome.ts` (aucune des trois ne doit l'enrichir). Aucun fichier de code commun.

**Axes exercés** : le `catch` (l. 830-845) et la garde (l. 738-739), lus ligne par ligne, y compris le chemin de succès ; `isSettlementOutcomeUnknown` (définition et emplois) ; `SupplierInvoiceNotice` (props génériques : texte, lien, boutons passés par l'appelant — **convient à une facture client**, aucun texte ni lien fournisseur en dur ; seul son nom et son dossier sont mal placés, V1-L5) ; le lien de vérification, de bout en bout (`initFromUrl`, `VALID_SORT_BY`, `syncUrl`, `InvoiceSortBy::CreatedAt` → `i.created_at`, filtre `contact_id`) — il existe et trie bien ; la décision D6 (a) contre `updateInvoice`, la modale et la recherche d'issues ; tests et mutations (tuabilité de chacune) ; manuel FR `.tex` (section 1724-1741 et les trois sections « Si la réponse se perd » voisines) ; recette visuelle (états, base jetable) ; modules (deux : `components/invoices`, `kesh-i18n`) ; i18n (préfixes, périmètre de `lint-i18n-ownership`) ; duplication avec 75-3/75-4 ; recherche d'issues couvrantes (lecture `gh` seulement).

**Axes non exercés** : le **PDF** du manuel (sans objet à ce stade : la règle neuve n'est pas écrite ; à faire en revue de code, aplati) ; manuels DE/IT/EN (README seuls, rien à écrire) ; rien n'a été **exécuté** — ni Vitest, ni E2E, ni mutation : la tuabilité est raisonnée ; le comportement réel de jsdom sur Entrée (V1-2) est raisonné, le remède (`fireEvent.submit`) l'évite ; l'inventaire AC8 des sites qui écrivent la saisie n'est pas dressé (renvoyé au développement par la fiche) ; le backend (aucune unicité d'un brouillon) lu au repository seulement, sans test.

**Statut : reste `drafted`.** La passe rend six MEDIUM : une **passe 2 complète** suit (Sonnet, contexte frais), sur la fiche remédiée. Deux issues à ouvrir par l'orchestrateur (V1-5, V1-L5) : leurs numéros s'écriront ici.

## Change Log

- 2026-12-02 — fiche rédigée (Sonnet 5.5), `drafted`. Constats relus à `36ecc85b5` ; l'issue est encore présente ; la garde synchrone existe déjà (l. 738-739) et n'est que figée ; le défaut est la sortie du `catch` (l. 830-844). Motif retenu : celui de la 48-12b réemployé sans mécanisme neuf (`isSettlementOutcomeUnknown`, `SupplierInvoiceNotice`, forme E6/J6). Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
- 2026-12-02 — validation P1 (Opus 5.5, complète, contexte frais) : 0 C / 0 H / 6 M / 6 L, tous remédiés dans la fiche (§ *Validation P1*). Statut inchangé, `drafted` : passe 2 complète à lancer (Sonnet). Deux issues à ouvrir par l'orchestrateur (modification annoncée en échec ; déplacement de `SupplierInvoiceNotice`).
