# Story 114-6 : pages et accessibilité — Paramètres, postes ouverts, fiche d'écriture, comptes bancaires, bannière de démonstration (lot sans risque)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5, `bmad-create-story`, sans interaction). Code lu dans le worktree `kesh-114-6`, branche `story/114-6-pages-et-accessibilite`, partie de `origin/epic/114-nettoyage` (tête `12fb3148e`, kickoff de l'epic, = `main` après la v0.29.0 pour tout le code). Sources : fichier d'epic `_bmad-output/planning-artifacts/epic-114-nettoyage.md` § 114-6 ; notes de tri `kesh-gate-logs/e114/verif-D.md`, `verif-E.md`, `verif-H.md` ; les sept issues (`gh issue view`, lecture seule). Chaque prémisse a été relue au code ; les numéros de ligne ci-dessous sont ceux d'aujourd'hui. **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : balisage, un dialogue remplacé par le composant du projet, des libellés, une ligne supprimée, une navigation attendue ; **aucune règle métier, aucune migration, aucun contrat d'API**. Release visée : v0.29.1.*

## Story

En tant qu'utilisateur de Kesh, au clavier ou avec un lecteur d'écran,
je veux que les listes de définitions des Paramètres et des postes ouverts soient bien formées, que chaque champ de la société porte son nom, que les confirmations de la fiche d'écriture gardent le focus, que les en-têtes de cette fiche suivent la langue de l'installation, qu'un compte archivé lié reste nommé quand une relecture échoue, et qu'un échec de navigation après la réinitialisation de la démonstration soit dit,
afin que l'interface soit lisible et prévisible, sans rien changer à ce que Kesh comptabilise.

## Décompte (recompté depuis le fichier d'epic, § 114-6, le 2026-12-24)

**7 issues listées, 7 retenues, toutes fermes** ; 0 conditionnelle ; 0 sortie. Ventilation : **2 P3** (#1848, #1199), **5 P4** (#1945, #2194, #1946, #1778, #1860) ; **4 portent `bug`** (#1945, #1946, #1848, #1860), **3 `technical-debt`** (#2194, #1778, #1199). Total : 2 + 5 = 7 ; 4 + 3 = 7.

## Questions au Project Lead (la fiche ne tranche pas ; recommandation donnée)

- **Q1 — Fichiers hors de la liste du fichier d'epic.** La liste de la 114-6 nomme les cinq fichiers de production, deux specs E2E et les catalogues. La story doit aussi toucher, pour prouver et documenter : (a) les **tests unitaires colocalisés** des fichiers déclarés — `routes/(app)/settings/settings-page.test.ts`, `lib/features/open-items/OpenItemsTable.test.ts`, `routes/(app)/journal-entries/[id]/journal-entry-page.test.ts`, `routes/(app)/bank-accounts/bank-accounts-page-links.test.ts`, `lib/shared/components/DemoBanner.test.ts` ; (b) un **assistant de test neuf** `lib/shared/utils/definition-list.test-helper.ts` (contrôle de structure d'un `<dl>`, partagé par #1945 et #1946) ; (c) `tests/e2e/journal-entries.spec.ts` (piège du focus, #1848) ; (d) trois **chapitres du manuel** : `conseils-d-utilisation-au-quotidien.tex` (#1848, phrase devenue fausse), `onboarding.tex` (#1199), `comptes-bancaires.tex` (#1860) ; (e) `i18n-keys.test.ts` (`sitesTotal`, déjà déclaré comme partagé). Aucun de ces fichiers n'est nommé par une autre story de l'epic (relu au § *Fichiers et modules déclarés*) ni par un autre epic (`kesh-gate-logs/e114/fichiers-autres-epics.txt`, grep vide). **Recommandation : accepter** ; aucun ne change de règle, et sans (d) la story laisserait une promesse fausse au manuel (#1848).
- **Q2 — #1778, voisins du même fichier.** La fiche d'écriture garde d'autres libellés en dur que les quatre en-têtes de l'issue : `<dt>` « Date » (`+page.svelte:959`), « Journal » (`:964`), « Libellé » (`:968`), le bouton « Retour » (`:682`), et le titre « Écriture n°… » (`:676` `<title>`, `:812` et `:833` `<h1>`). Aucune issue ouverte ne les couvre (`gh issue list --state all --search "libellés en dur journal-entries"` : #1778 seule ouverte ; #339 fermée). **Recommandation** : traiter dans le même patch les quatre sites **sans argument**, qui ont déjà leur clé (`journal-entries-col-date`, `journal-entries-col-journal`, `journal-entries-col-description`, `common-back`) ; **ne pas** traiter le titre « Écriture n° { $number } » : il demande une clé neuve à argument, dont Fluent entoure la valeur de marques d'isolation bidi (U+2068/U+2069, `settings/+page.svelte:48-52`), ce qui casse les assertions `Écriture n°12` des tests unitaires et E2E ; l'orchestrateur ouvre une issue pour lui.
- **Q3 — #1860, la lecture en double.** L'issue note aussi qu'une lecture `fetchAccounts(true)` part à chaque relecture, en plus de `fetchAccounts(false)` (`bank-accounts/+page.svelte:381-382`). Ce n'est pas un défaut visible ; n'en garder qu'une changerait les cas d'échec (une seule lecture pour deux listes). **Recommandation** : ne pas le coder, l'écrire en angle mort assumé dans cette fiche, et fermer #1860 sur le correctif d'affichage en citant cet angle mort.

## Ce qui se lit au code (tête `12fb3148e`)

| Issue | Prio | Constat relu au code | Décision |
|---|---|---|---|
| **#1945** | P4 | `settings/+page.svelte:972` `<dl class="grid grid-cols-2 …">` (section Organisation) : **six** `<p>` enfants d'un `<div>` du `<dl>`, hors `<dt>`/`<dd>` : `:1086` (avis « pays inconnu », conditionnel), `:1094` (aide de l'adresse), `:1142` (aide IDE), `:1205` (aide de l'e-mail), `:1285` et `:1291` (aides du téléphone et du site web). Les boutons, eux, sont tous dans un `<dd>` (`:977-999`, `:1031-1083`, `:1106-1128`, `:1159-1189`, `:1220-1268`, et les `<dd>` de lecture) : la partie « boutons » de l'issue est déjà vraie. Exception : `tests/e2e/account-links-k9.spec.ts:214` `axeSansViolation(page, 'main', ['dl.grid-cols-2'])`, commentaire `:209-213`. | **retenue** (§ 1) |
| **#2194** | P4 | Même page. **Cinq** champs sans nom accessible relié (ni `id`+`label for`, ni `aria-labelledby`, ni `aria-label`) : `:979` nom, `:1108` IDE, `:1163` e-mail, `:1224` téléphone et `:1234` site web (ces deux-là n'ont qu'un `placeholder`). Ensemble clos des champs de la page, relevé par `grep -n "<Input\|<input\|<select\|<textarea"` : les cinq champs d'adresse (`:1039-1059`) et les trois champs du verrou (`:1410`, `:1433`, `:1439`) ont un `id` ; restent ces cinq. | **retenue** (§ 2) |
| **#1946** | P4 | `lib/features/open-items/OpenItemsTable.svelte:196` `<dl … data-testid="open-items-footer">` ; `:217-225` `{#if equal}<p data-testid="open-items-balance-equal">` enfant direct du `<dl>`. Exceptions : `tests/e2e/account-links.spec.ts:573` et `:842` (`['[data-testid="open-items-footer"]']`), commentaires `:571-572` et `:841`. | **retenue** (§ 3) |
| **#1848** | P3 | `journal-entries/[id]/+page.svelte:1090-1161` (contre-passation) et `:1164-1206` (suppression) : deux `<div class="fixed inset-0 … " role="dialog" aria-modal="true">` écrits à la main (les lignes 799 et 873 de l'issue sont périmées). Ni piège du focus, ni page inerte, ni Échap. C'est le **seul** fichier du frontend qui écrit encore un `role="dialog"` à la main (`grep -rln 'role="dialog"' frontend/src --include=*.svelte` : cette page et `AccountInfo.svelte`, une bulle). Le composant du projet : `$lib/components/ui/dialog` (bits-ui 2.16), modèle `lib/features/invoices/WriteOffDialog.svelte:119-128`. | **retenue** (§ 4) |
| **#1778** | P4 | Même page, `:976` « Compte », `:978` « Compte analytique », `:980` « Débit », `:981` « Crédit » en dur (les lignes 646-651 de l'issue sont périmées). Les clés existent déjà dans les quatre catalogues : `journal-entry-form-col-account`, `-project`, `-debit`, `-credit` (`fr-CH/messages.ftl:387`, `:393-395`), employées par `JournalEntryForm.svelte:1035-1036`, `:1471`, `:1491`. Valeurs fr-CH identiques au texte actuel. Le lint de propriété ne contrôle que `src/lib/features` (`scripts/lint-i18n-ownership.js:16-17`) : la route peut les employer. | **retenue** (§ 5) |
| **#1860** | P4 | `bank-accounts/+page.svelte:407-411` : sur échec de `fetchAccounts(true)` et hors relecture silencieuse, `labelAccounts = []` ; `accountLabel` (`:513-526`) ne trouve alors plus le compte archivé (absent de `accounts`, lu par `fetchAccounts(false)`) et rend `missingAccountLabel()` « (compte introuvable) » (`:529-531`). Le doc-comment de `reload` (`:362-371`) dit déjà que la relecture silencieuse garde les valeurs précédentes. | **retenue** (§ 6) |
| **#1199** | P3 | `lib/shared/components/DemoBanner.svelte:27` `goto('/onboarding')` sans `await`, dans le `try` de `handleReset` (`:23-49`) : un rejet de la navigation n'est ni attendu ni signalé. Le `resetting` qui « reste vrai » de l'issue est sans effet : la réinitialisation passe `isDemo` à faux et le layout démonte la bannière (`routes/(app)/+layout.svelte:394`). Même forme corrigée par la 36-17 : `routes/onboarding/+page.svelte:134-141` (`try { await goto('/') } catch { … 'onboarding-demo-navigate-error' … }`). | **retenue** (§ 7) |

**Sorties** : aucune. Aucune prémisse fausse ni déjà corrigée.
**Stories de correction** : aucune. Aucune issue ne demande de changer une règle métier, une migration ni l'API.

## § 1 — #1945 : la liste de définitions de la section Organisation

**Remède.** Chacun des six `<p>` (`:1086`, `:1094`, `:1142`, `:1205`, `:1285`, `:1291`) devient un `<dd>` de son groupe, en gardant classes et `data-testid` : `<dd class="mt-1 text-xs text-text-muted">…</dd>` (et `text-warning` pour `:1086`). Le `<div>` qui groupe un `<dt>` et ses `<dd>` est permis dans un `<dl>` ; il ne doit contenir que des `<dt>`/`<dd>`. Puis retirer l'exception de `account-links-k9.spec.ts:214` (appel sans troisième argument) et réécrire le commentaire `:209-213` en une ligne qui dit que la page entière est contrôlée. **À préserver** : l'aspect (un `<dd>` est un bloc comme un `<p>` ; vérifier à la recette que la marge reste) ; les `data-testid` (`settings-company-address-country-unknown` est lu par les tests de l'adresse, `settings-page.test.ts:568-600`).

**Critère.** Aucun enfant d'un `<dl>` de la page n'est autre chose que `<dt>`, `<dd>` ou un `<div>` ; aucun enfant d'un tel `<div>` n'est autre chose que `<dt>`/`<dd>`. axe ne relève plus `definition-list` (ni aucune autre règle) sur `main` des Paramètres.

**Preuve.** (1) Assistant neuf `lib/shared/utils/definition-list.test-helper.ts` : `malformedDefinitionListChildren(root: ParentNode): string[]` parcourt chaque `dl` du DOM rendu et rend la liste des enfants fautifs (balise et `data-testid`) ; vide = bien formé. Test dans `settings-page.test.ts` : Administrateur, société avec `addressCountryKnown: false` (le site conditionnel `:1086` est rendu), lecture puis **chaque** mode édition ouvert à tour de rôle (nom, adresse, IDE, e-mail, téléphone) ; l'assertion attend `[]`. **Rouge sans le correctif** : six `p` relevés (cinq hors du cas « pays inconnu »). Sonde positive dans le test même : un `<dl><p></p></dl>` monté à part rend une entrée (l'assistant ne passe pas à vide). (2) E2E : `account-links-k9.spec.ts` sans exception ; il rougirait sur `definition-list` avec le balisage d'avant.

## § 2 — #2194 : nom accessible des champs de la société

**Remède.** Sans clé neuve :
- **nom, IDE, e-mail** : un `id` sur le `<dt>` du groupe (`settings-field-name-label`, `settings-field-ide-label`, `settings-field-company-email-label`) et `aria-labelledby` vers lui sur l'`Input` (`:979`, `:1108`, `:1163`) ; le composant `Input` transmet les attributs (`components/ui/input/input.svelte:13-21`, `...restProps`) ;
- **téléphone, site web** : leur `<dt>` commun dit « Téléphone · Site web » (`:1215-1218`) ; chaque champ reçoit `aria-label={msg('settings-field-company-phone', 'Téléphone')}` et `aria-label={msg('settings-field-company-website', 'Site web')}` (clés existantes, mêmes replis que les `placeholder` voisins).

**Critère.** Chacun des cinq champs se retrouve par son intitulé (`getByLabelText`) ; les huit autres champs de la page gardent leur `label for`.

**Preuve.** Test dans `settings-page.test.ts` (Administrateur) : ouvrir chaque mode édition, puis `getByLabelText('Nom')`, `getByLabelText('IDE')`, `getByLabelText('E-mail (adresse de réponse)')`, `getByLabelText('Téléphone')`, `getByLabelText('Site web')` rendent l'`input` dont le `data-testid` est `settings-company-{name,ide,email,phone,website}-input`. **Rouge sans le correctif** : les cinq requêtes échouent (un `placeholder` n'est pas un intitulé pour `getByLabelText`). Les E2E des champs (`company-name.spec.ts`, `company-ide.spec.ts`, `company-contact-details.spec.ts`, `company-name-header.spec.ts`) passent par `data-testid` : inchangés.

## § 3 — #1946 : le pied de la liste des postes ouverts

**Remède.** Sortir le paragraphe du `<dl>` sans changer l'aspect : un `<div class="space-y-1 rounded border bg-gray-50 p-3 text-sm" data-testid="open-items-footer">` porte le cadre gris ; dedans, le `<dl class="space-y-1">` avec ses deux groupes, puis `{#if equal}<p … data-testid="open-items-balance-equal">…</p>{/if}` après `</dl>`. Puis retirer les exclusions de `account-links.spec.ts:573` et `:842` (appel `axe563(page, 'main')`) et leurs commentaires (`:571-572`, `:841`).

**Critère.** Aucun `p` enfant d'un `dl` dans le pied, dans les deux états (égalité ou non) ; la phrase d'égalité reste dans le cadre gris.

**Preuve.** `OpenItemsTable.test.ts`, bloc « AC8 — le pied » : rendu `openTotal = balance` (la phrase est rendue) ; `malformedDefinitionListChildren(container)` attend `[]` — **rouge sans le correctif** (un `p` relevé). E2E : `account-links.spec.ts` sans exclusion aux deux sites. **À contrôler à l'étape 0** : que l'état d'égalité est bien atteint dans ces deux tests (l'exclusion avait été posée parce qu'axe rougissait, ce qui le suggère) ; sinon, l'E2E ne prouve pas et seul le test unitaire porte la preuve, ce qui se dit au Dev Agent Record.

## § 4 — #1848 : les confirmations de la fiche d'écriture passent au composant de dialogue

**Remède.** Remplacer les deux `div[role=dialog]` (`:1090-1161`, `:1164-1206`) par `Dialog.Root` / `Dialog.Content` / `Dialog.Header` / `Dialog.Title` / `Dialog.Description` / `Dialog.Footer` de `$lib/components/ui/dialog`, sur le modèle de `WriteOffDialog.svelte:119-128` :
- contre-passation : `open={entry !== null && (reverseConfirm === 'today' || (reverseConfirm === 'nextYear' && nextYear.kind === 'open'))}`, `onOpenChange={(v) => { if (!v) reverseConfirm = null; }}` ; suppression : `open={showDeleteConfirm && entry !== null}`, `onOpenChange={(v) => { if (!v) showDeleteConfirm = false; }}` ;
- pendant l'envoi (`reversing`, `deleting`) : `escapeKeydownBehavior="ignore"`, `interactOutsideBehavior="ignore"`, `showCloseButton={false}` — sinon un refus du serveur s'afficherait dialogue fermé ;
- **garder** : les textes et clés, les `data-testid` (`reverse-entry-confirm`, `reverse-entry-next-year-confirm`, `reverse-entry-next-year-dialog-body`, `delete-entry-cancel`, `delete-entry-confirm`), les identifiants `reverse-confirm-title`/`-desc` et `delete-confirm-title`/`-desc` (passer `id` à `Dialog.Title`/`Dialog.Description` ; si bits-ui le refuse, adapter les deux assertions `journal-entry-page.test.ts:550-553` à `getByRole('dialog', { name })`), la fermeture par `loadEntry` (`:293-294`, revue B-1 de la 29-1b) et la logique de `confirmReverse`/`confirmDelete` (`:618-670`), inchangée.

**Ce qui change à l'écran.** La page derrière devient inerte, Tab reste dans le dialogue, Échap et un clic à côté le ferment (hors envoi), une croix *Fermer* paraît, le focus revient au bouton qui l'a ouvert. Conséquence à écrire : un message d'erreur en bas à droite n'est plus atteignable tant que le dialogue est ouvert — cas du refus d'une contre-passation datée du jour, qui garde le dialogue ouvert (`:656-668`) ; c'est la règle générale du manuel (`conseils-d-utilisation-au-quotidien.tex:117`), dont la parenthèse « une fenêtre faite à la main, comme celle d'annulation d'une écriture, le laisse atteignable tout de suite » devient **fausse** et se retire (tâche *Manuel*).

**Critère.** Dans les deux dialogues : Tab et Maj+Tab ne sortent pas du dialogue ; Échap le ferme sans rien envoyer ; pendant l'envoi, Échap ne le ferme pas.

**Preuve.** (1) Unitaire, `journal-entry-page.test.ts` : ouvrir chaque dialogue, `fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' })` (forme de `invoices-list-delete-reopen.test.ts:135`), puis `queryByRole('dialog')` nul et aucun appel à `reverseJournalEntry`/`deleteJournalEntry` — **rouge sans le correctif** (le dialogue à la main ignore Échap). (2) E2E, `journal-entries.spec.ts`, près du test de suppression (`:627-649`) : ouvrir la confirmation de suppression, presser Tab quatre fois et vérifier à chaque fois `document.activeElement?.closest('[data-slot="dialog-content"]')` (forme de `vat-assistant.spec.ts:414-418`, #1655) — **rouge sans le correctif** (le focus part dans la page). Les tests unitaires et E2E existants (`journal-entry-page.test.ts:540-595`, `theme-couleurs.spec.ts:130`, `fiscal-year-closing-journey.spec.ts`, `journal-entries.spec.ts:627-732`) passent par les `data-testid` et doivent rester verts.

## § 5 — #1778 : en-têtes du tableau des lignes

**Remède.** `:976` `{i18nMsg('journal-entry-form-col-account', 'Compte')}`, `:978` `{i18nMsg('journal-entry-form-col-project', 'Compte analytique')}`, `:980` `{i18nMsg('journal-entry-form-col-debit', 'Débit')}`, `:981` `{i18nMsg('journal-entry-form-col-credit', 'Crédit')}` : clés existantes, replis identiques à ceux de `JournalEntryForm.svelte` (garde `i18n-un-repli-par-cle.test.ts`). Aucune clé neuve. Voisins : selon Q2.

**Critère.** Les quatre en-têtes passent par le catalogue ; en de-CH la fiche lit « Konto », « Analytisches Konto », « Soll », « Haben ».

**Preuve.** `journal-entry-page.test.ts` tient déjà l'ensemble `keysAsked` des clés demandées (`:42-52`) : un test rend une écriture avec projets et attend les quatre clés dans `keysAsked` — **rouge sans le correctif** (aucune n'est demandée par la page). Grep de clôture (valeur, non formulation) : `grep -nE '>(Compte|Compte analytique|Débit|Crédit)<' 'frontend/src/routes/(app)/journal-entries/[id]/+page.svelte'` vide.

## § 6 — #1860 : le compte archivé lié reste nommé quand la relecture échoue

**Remède.** Supprimer la branche `else if (!silent) { labelAccounts = []; }` (`:409-411`) : sur échec, la liste des libellés garde sa valeur précédente, comme en relecture silencieuse. Mettre à jour le doc-comment de `reload` (`:362-371`) et celui de `labelAccounts` (`:111`) : la liste des libellés n'est jamais vidée par un échec.

**Critère.** Un compte archivé lié, affiché « 1099 — Ancienne banque (archivé) » après une première lecture, garde ce libellé quand une relecture (bascule *Afficher les archivés*, ou relecture après un geste) voit échouer `fetchAccounts(true)`.

**Preuve.** `bank-accounts-page-links.test.ts` (mock `fetchAccountsMock(includeArchived)`, `:27-29`, `:134-137`) : première lecture verte, puis `fetchAccountsMock` rejette pour `includeArchived === true`, bascule `toggle-archived` ; le lien du compte lié lit toujours `1099 — Ancienne banque (archivé)` — **rouge sans le correctif** (« (compte introuvable) »).

**Angle mort assumé (écrit, non codé)** : si la **première** lecture de la page échoue, la liste est vide et le compte archivé lié se lit « (compte introuvable) » jusqu'à un rechargement réussi (cas rare, affichage seul, aucun effet sur les comptes). Une phrase au manuel (tâche *Manuel*).

## § 7 — #1199 : la navigation vers l'assistant après la réinitialisation

**Remède.** Dans `handleReset` (`DemoBanner.svelte:23-49`), sortir la navigation du `try` de la réinitialisation et l'attendre dans le sien, comme la 36-17 :

```ts
await onboardingState.resetDemo();   // dans le try existant, avec ses trois messages
showConfirm = false;
…
try { await goto('/onboarding'); }
catch { notifyError(msg('demo-reset-navigate-error', "L'instance est réinitialisée, mais l'assistant de configuration n'a pas pu s'ouvrir : rechargez la page.")); }
```

**Ne pas** faire tomber l'échec de la navigation dans le `catch` existant : il dirait « Erreur lors de la réinitialisation » alors que la réinitialisation a réussi et que les données sont vidées — message faux. Clé neuve `demo-reset-navigate-error` dans les quatre catalogues (espace `demo-`, global pour le lint) : fr-CH ci-dessus ; de-CH « Die Instanz wurde zurückgesetzt, aber der Einrichtungsassistent konnte nicht geöffnet werden: Laden Sie die Seite neu. » ; it-CH « L'istanza è stata reimpostata, ma non è stato possibile aprire l'assistente di configurazione: ricaricate la pagina. » ; en-CH « The instance has been reset, but the setup assistant could not be opened: reload the page. » (à relire contre le glossaire de chaque locale).

**Critère.** Réinitialisation réussie puis navigation rejetée : un seul message, le neuf ; jamais « Erreur lors de la réinitialisation ».

**Preuve.** `DemoBanner.test.ts` (son `i18nMsg` rend `clé::repli`, `:13-16`) : `resetDemo` résolu, `goto` mocké en rejet ; `notifyError` appelé une fois avec `demo-reset-navigate-error::…` — **rouge sans le correctif** (le rejet n'est pas attrapé : `notifyError` n'est pas appelé). Le mock `vi.mock('$app/navigation', () => ({ goto: vi.fn() }))` (`:23`) devient pilotable (`vi.hoisted`). Les trois tests de refus (`:33-…`) restent verts.

## Critères d'acceptation

1. **AC1 (#1945)** : les `<dl>` des Paramètres sont bien formés dans tous les modes ; l'exception de `account-links-k9.spec.ts` est retirée ; rouge sans correctif (§ 1).
2. **AC2 (#2194)** : les cinq champs de la société se retrouvent par leur intitulé ; rouge sans correctif (§ 2).
3. **AC3 (#1946)** : le pied des postes ouverts est bien formé, la phrase d'égalité dans le cadre ; exclusions retirées ; rouge sans correctif (§ 3).
4. **AC4 (#1848)** : les deux confirmations de la fiche d'écriture piègent le focus, ferment par Échap hors envoi ; textes, `data-testid` et logique inchangés ; rouge sans correctif (§ 4).
5. **AC5 (#1778)** : les quatre en-têtes passent par le catalogue, sans clé neuve ; rouge sans correctif (§ 5).
6. **AC6 (#1860)** : un échec de relecture ne vide pas les libellés ; rouge sans correctif (§ 6).
7. **AC7 (#1199)** : l'échec de la navigation après réinitialisation est dit par son propre message ; rouge sans correctif (§ 7).
8. **AC8 (manuel)** : toute règle visible touchée est au manuel FR, la phrase devenue fausse est retirée (tâche *Manuel*) ; `textes_coherents` vert.

## Fichiers touchés et recoupements

**Production** (cinq modules du frontend, borne de la règle de splitting atteinte sans la dépasser : route `settings`, feature `open-items`, route `journal-entries/[id]`, route `bank-accounts`, `shared/components`) : `routes/(app)/settings/+page.svelte`, `lib/features/open-items/OpenItemsTable.svelte`, `routes/(app)/journal-entries/[id]/+page.svelte`, `routes/(app)/bank-accounts/+page.svelte`, `lib/shared/components/DemoBanner.svelte`, les quatre `crates/kesh-i18n/locales/*/messages.ftl` (une clé : `demo-reset-navigate-error`).
**Tests** : `account-links-k9.spec.ts`, `account-links.spec.ts` (déclarés) ; et, sous réserve de Q1, les cinq tests colocalisés, `definition-list.test-helper.ts`, `journal-entries.spec.ts`, `i18n-keys.test.ts`.
**Manuel** (sous réserve de Q1) : `conseils-d-utilisation-au-quotidien.tex`, `onboarding.tex`, `comptes-bancaires.tex`.

**Partagés avec les autres stories de l'epic** (rédigées en parallèle) : les **catalogues i18n** (114-3, 114-4, 114-5 si #1170 tient, 114-6) — la 114-6 n'écrit que sa clé, dans **un bloc à elle**, placé sous les autres clés `demo-` (`messages.ftl:113-121` dans chaque locale) ; un conflit se résout en gardant les deux côtés ; et le **compteur `sitesTotal`** d'`i18n-keys.test.ts` (5736 à la tête `12fb3148e`, `:1893`) : la story le relève par la garde sur sa branche, avec sa ligne d'annotation, et il **se recompte après chaque fusion** dans l'epic (jamais additionné à la main). Delta attendu, à confirmer par la garde : + 4 (#1778) + 2 (#2194) + 1 (#1199), + 4 si Q2 est acceptée ; les sites remplacés à l'identique (#1945, #1848) ne changent pas le compte. **Lecture seule** : `onboarding.tex` est cité (`:172`) par la 114-3 pour #1223, sans écriture : pas de conflit si la 114-3 n'y écrit pas ; à vérifier à la fusion.

## Tâche « manuel » (FR seulement : les manuels DE/IT/EN ne sont pas encore traduits)

Règles visibles touchées, chacune écrite **une fois**, avec un repère `% R<n>` libre (chercher le dernier `R` employé sur `main` et sur les branches `story/114-*` poussées) :

1. **#1848** — `conseils-d-utilisation-au-quotidien.tex:117` : retirer la parenthèse « (une fenêtre faite à la main, comme celle d'annulation d'une écriture, le laisse atteignable tout de suite) », devenue fausse (plus aucune fenêtre faite à la main, § 4). `ecritures-comptables.tex` (`:242` *Modifier ou supprimer*, `:753` *Contre-passer*) ne décrit pas la fermeture des confirmations : la note générale `annexes.tex:181-184` (« Échap ferme les boîtes de dialogue qui le prennent en charge ») suffit, rien à ajouter.
2. **#1199** — `onboarding.tex`, liste `\keshregles` sous « Pour quitter la démonstration » (`:73-82`) : une puce « Si la page de l'assistant ne s'ouvre pas après la réinitialisation, Kesh le dit (« L'instance est réinitialisée, mais l'assistant… ») : la réinitialisation est faite ; rechargez la page. »
3. **#1860** — `comptes-bancaires.tex:17`, après « Un compte archivé s'affiche « numéro — nom (archivé) » » : « Si la relecture du plan comptable échoue, le libellé déjà affiché reste ; si elle échoue dès l'ouverture de la page, le compte se lit « (compte introuvable) » : rechargez la page. »
4. **#1945, #2194, #1946, #1778** : aucune règle visible nouvelle (balisage, noms accessibles, traduction de libellés existants).

**Grep du symptôme sur tout le dépôt** (valeur, pas formulation ; code, fiches, doc-comments, tests, i18n des quatre locales, replis Svelte, manuels, site), sites traités dans le même patch ou nommés au Dev Agent Record :
- #1945 : `grep -rn "dl.grid-cols-2" frontend` ; #1946 : `grep -rn 'open-items-footer' frontend` (après le patch : le seul `data-testid` du cadre, aucune exclusion axe) ;
- #1848 : `grep -rn 'role="dialog"' frontend/src --include=*.svelte` (reste `AccountInfo.svelte`, bulle, hors lot) ; `grep -rn "faite à la main" docs website README.md` (vide après le patch) ;
- #1778 : grep du § 5 ;
- #1860 : `grep -rn "labelAccounts = \[\]" frontend/src` (vide) ;
- #1199 : `grep -rn "goto(" frontend/src/lib/shared/components` (chaque appel attendu ou motivé) ; `grep -rn "demo-reset-navigate-error" crates/kesh-i18n frontend/src docs` (quatre catalogues, un site, le manuel).

Les documents pour l'utilisateur ne nomment que des numéros de release, jamais un epic (ni « Epic N » ni « Epic~N »). Passe de validation : PDF aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; les PDF ne se régénèrent pas dans la story.

## Gates (CLAUDE.md § *Test Locally First* ; fichier d'epic § *Gates*)

- **Front** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` (sous `scripts/mem-guard.sh`).
- **Rust** : catalogues et manuel touchés → `cargo nextest run -E 'binary(textes_coherents)'` et la parité des locales de `kesh-i18n` (`cargo test -p kesh-i18n`) en gate ciblé ; **gate complet** (base remise à zéro) à la clôture, comme pour chaque story de l'epic.
- **E2E complet** au dernier commit de code (montage de `docs/testing.md` § *Prérequis Playwright local*, `LANG=fr_CH.UTF-8` installée) ; « vert » = seulement les échecs attendus de `docs/testing.md` § *Les échecs attendus*, jugés fichier par fichier. Specs à regarder d'abord : `account-links-k9`, `account-links`, `journal-entries`, `theme-couleurs`, `fiscal-year-closing-journey`, les `company-*`.
- Le story file n'affirme que ce qui a tourné.

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e114/114-6/`, thème clair, base de démonstration)

Contrôles visibles touchés : (a) **dialogues de contre-passation** (du jour et, si un exercice suivant est ouvert, au début de l'exercice suivant) et **de suppression**, ouverts, puis pendant l'envoi si l'état se saisit ; (b) **section Organisation** des Paramètres en lecture et en modification (nom, adresse avec l'avis « pays inconnu » si la démonstration permet de le provoquer, IDE, e-mail, téléphone) — l'aspect doit être inchangé ; (c) **pied des postes ouverts** avec la phrase d'égalité — inchangé ; (d) **fiche d'écriture** en de-CH (en-têtes traduits) ; (e) **comptes bancaires** avec un compte archivé lié (état nominal ; l'échec de lecture se prouve par le test, non par capture) ; (f) le **message de #1199** n'a pas de capture utile (navigation à faire échouer) : le test le porte. Avant/après pour (a) à (d). Captures jointes au Dev Agent Record et au prompt de la revue de code.

## Tâches (tests d'abord)

0. [ ] **Étape 0** : reprendre la tête de `epic/114-nettoyage` ; relire chaque ligne citée (les numéros bougent) ; vérifier le § 3 (état d'égalité atteint dans les deux tests E2E) ; consigner les réponses à Q1-Q3.
1. [ ] Assistant `definition-list.test-helper.ts` + sonde positive ; tests rouges #1945, #1946 ; commit « tests rouges ».
2. [ ] #1945 et #1946 : balisage ; exceptions E2E retirées ; commit.
3. [ ] #2194 : test rouge, `aria-labelledby` / `aria-label` ; commit.
4. [ ] #1778 (et voisins selon Q2) : test rouge (`keysAsked`), clés ; commit.
5. [ ] #1848 : tests rouges (unitaire Échap, E2E Tab), passage à `ui/dialog` ; commit.
6. [ ] #1860 : test rouge, ligne supprimée, doc-comments ; commit.
7. [ ] #1199 : test rouge, navigation attendue, clé dans les quatre locales ; commit.
8. [ ] `sitesTotal` relevé par la garde, ligne d'annotation ; commit.
9. [ ] Manuel (§ *Tâche « manuel »*) et grep du symptôme ; commit.
10. [ ] Recette visuelle.
11. [ ] Gates (§ *Gates*) ; push de la seule branche `story/114-6-pages-et-accessibilite` à chaque étape.

## Notes de version (pour le CHANGELOG ; sans nom d'epic)

- Les confirmations de contre-passation et de suppression d'une écriture gardent le focus clavier et se ferment par Échap, comme les autres fenêtres de Kesh.
- Les en-têtes du tableau des lignes de la fiche d'une écriture suivent la langue de l'installation.
- Les champs de la société, dans les Paramètres, sont annoncés par leur intitulé aux lecteurs d'écran ; les listes de la section Organisation et du pied des postes ouverts sont mieux structurées pour eux.
- Comptes bancaires : un compte comptable archivé lié reste nommé quand une relecture du plan comptable échoue.
- Démonstration : si l'assistant de configuration ne s'ouvre pas après la réinitialisation, Kesh le dit et invite à recharger la page.
- Sans migration, sans changement de l'API.

## Angles morts assumés

- #1860 : échec de la **première** lecture du plan (§ 6) ; la lecture en double à chaque relecture (Q3).
- #1848 : un message d'erreur reste inatteignable tant qu'un dialogue est ouvert (règle générale, `conseils-d-utilisation-au-quotidien.tex:117`).
- #1199 : SvelteKit rejette rarement un `goto` ; le message couvre ce cas, sans plus.

## Hors périmètre

- Les autres stories de l'epic (114-1 à 114-5) ; `AccountInfo.svelte` (bulle, non un dialogue modal) ; le titre « Écriture n° { $number } » de la fiche (Q2, issue à ouvrir par l'orchestrateur) ; tout autre `<dl>` du frontend non nommé ici.

## Dev Notes

- **Ce que fait chaque fichier aujourd'hui, et ce qui doit rester** : Paramètres — édition champ par champ, conflits de version (`CompanyConflictNotice`, `describedBy`), garde des modifications non enregistrées (`beforeNavigate`) : rien de cela ne bouge, seuls balisage et attributs ARIA changent. Postes ouverts — `equal` (`OpenItemsTable.svelte:44`, `sameAmount`) et les montants « du côté naturel » inchangés. Fiche d'écriture — `reverseConfirm` (`'today' | 'nextYear' | null`), `nextYear`, fermeture à chaque `loadEntry`, relecture sur refus « exercice suivant » : inchangés ; seul le conteneur des deux confirmations change. Comptes bancaires — `reload()` et son numéro de séquence, `silent`, `accountLabel` : seule la branche d'échec non silencieuse de `labelAccounts` change. Bannière — les trois messages de refus (#1961, 25-1a) inchangés.
- **Leçons de l'Epic 112** (fiche 112-5b) : la clé d'une autre feature est refusée par `lint-i18n-ownership` **dans `src/lib/features`** seulement (la route `journal-entries/[id]` n'y est pas : réemploi permis) ; un « avant » de recette peut s'obtenir en remettant l'ancienne classe dans le DOM de la même page, sans écraser de fichier ; la pollution E2E pendant un autre gate se rejoue avant d'être classée.
- **bits-ui 2.16** (`frontend/package.json:46`) est déjà la base de `ui/dialog` : pas de dépendance neuve, pas de recherche de version utile.

## Change Log

- 2026-12-24 — Fiche créée (Opus 5.5, `bmad-create-story`, sans interaction). 7 issues retenues, toutes fermes, 0 sortie ; trois questions au Project Lead (Q1 fichiers hors liste, Q2 voisins de #1778, Q3 lecture en double de #1860). Validation à lancer.
