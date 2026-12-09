# Story 99-1-contact-conflit-saisie-gardee : un conflit de version à la modification d'un contact garde la saisie, relit le contact et montre les valeurs enregistrées entre-temps

Status: done

*Fiche rédigée le 2026-12-09 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Worktree `kesh-99-1`, branche `story/99-1-contact-conflit-saisie-gardee` (partie de la branche de release du 2026-12-11). Fichier d'epic : `_bmad-output/planning-artifacts/epic-99-listes-et-contacts.md`. Release visée : v0.27.0 (provisoire). Issue : **#1370 (P3, `bug`, milestone v0.27.0)**. Modèles de forme : `96-4-comptes-bancaires-relecture-perimee.md`, `96-9-lot-factures-deja-en-lot.md`.*

## Story

En tant qu'utilisateur qui modifie un contact alors qu'un autre l'a modifié avant lui, je veux que **le formulaire reste ouvert avec ma saisie, que Kesh relise le contact et me montre ce qui a été enregistré entre-temps**, pour ne ni perdre ce que j'ai tapé, ni écraser sans le voir le travail d'un collègue.

## Constat, vérifié au code

Lu sur la branche le 2026-12-09. `gh issue view 1370` : ouverte, `bug`, `P3`, milestone `v0.27.0`. L'issue cite `contacts/+page.svelte:536` ; le code a bougé, le site est aujourd'hui `+page.svelte:595` (l'appel) et `:607-609` (le refus).

**Ce que l'utilisateur voit.**

1. Il ouvre *Modifier* sur un contact (`openEdit`, `:441-467` : la version lue est celle de la liste, `editing.version`).
2. Un autre utilisateur, un autre onglet ou une clé d'API enregistre le même contact entre-temps.
3. Il tape ses changements, clique *Enregistrer* : `updateContact(editing.id, { ...payload, version: editing.version })` (`:595`) reçoit `409 OPTIMISTIC_LOCK_CONFLICT`.
4. Le bloc `catch` (`:607-609`) fait `formOpen = false; conflictOpen = true;` : **le formulaire se ferme, sa saisie est perdue**, et un petit dialogue « Conflit de version — Ce contact a été modifié ailleurs. Voulez-vous recharger la version actuelle ? » n'offre qu'un bouton *Recharger* (`:1286`, texte en français en dur, sans clé i18n) qui relit la liste (`reloadAfterConflict`, `:678`). Il doit rouvrir *Modifier* et tout retaper. Le dialogue ne dit pas ce qui a changé.

**Effet sur les comptes : aucun.** Saisie perdue, aller-retour de plus ; pas d'écriture fausse. D'où P3 (comportement visible, pas de donnée altérée).

**Archivage** (`confirmArchive`, `:647-675`) : le même 409 ferme le dialogue d'archivage et ouvre le même dialogue de conflit. **Rien n'est perdu** (le dialogue d'archivage ne porte aucune saisie) : **inchangé**, hors défaut.

**Personnes de contact : pas le même défaut.** `ContactPersonsManager.svelte` n'offre que l'ajout et la suppression (`:55-103`) ; `updateContactPerson` existe dans `contact-persons.api.ts:39` mais **aucun écran ne l'appelle** (grep dans `frontend/src`). Aucun 409 de version n'y est possible depuis l'écran, et son erreur reste dans le gestionnaire (`error`), sans fermer le formulaire. **Rien à traiter**, et rien à tracer.

**Déjà couvert ?** Recherche faite : aucune autre issue ouverte ou fermée ne traite ce défaut du formulaire des contacts (#1369, voisine, porte sur les Comptes analytiques). Aucun commit déjà fusionné ne touche `:607-609`. Le défaut est **présent**.

**Les autres refus du même `catch` gardent déjà le formulaire** : `IDE_ALREADY_EXISTS` et `CLIENT_NUMBER_ALREADY_EXISTS` (`:610-632`) posent `formError` et laissent le formulaire ouvert ; `ILLEGAL_STATE_TRANSITION` (contact archivé entre-temps, `contacts.rs` repository `:547`) tombe dans le dernier `else` (`formError = err.message`). **Seul le 409 de version ferme.**

## Le motif déjà employé dans le dépôt

Trouvé et relu : **la règle du conflit de version de la société (story 34-6, #953), reprise pour les comptes bancaires (story 73-1a, #984)**, c'est-à-dire :

- `frontend/src/lib/features/settings/company-conflict.ts` : `companyEditConflict(base, stored, input, fields, normalizers)` compare **champ par champ** la copie prise à l'ouverture (`base`), les valeurs relues (`stored`) et la saisie (`input`), et rend `unchanged`, `already-saved` ou `changed`, avec les champs *repris* (non touchés, adoptent la valeur relue : fusion à trois voies) et *en conflit* ; `conflictNotice` en tire l'état d'avis.
- `frontend/src/lib/features/settings/CompanyConflictNotice.svelte` : sous chaque champ « Enregistré entre-temps : *valeur* » ou « Repris de l'enregistrement entre-temps : *valeur* » (clés `settings-company-conflict-changed` et `-merged`, génériques) ; l'avis de bloc dépend de l'appelant (région vive `role="status"`).
- `frontend/src/lib/features/bank-accounts/bank-account-conflict.ts` : l'adaptation à un écran (liste des champs, valeurs sous forme canonique de chaîne, normalisations propres).
- `routes/(app)/bank-accounts/+page.svelte:1126-1186` (`resolveEditConflict`) : sur `OPTIMISTIC_LOCK_CONFLICT` **seulement** (le code, jamais le statut), relit, juge, **ne renvoie rien** (« le clic suivant part avec la version fraîche, une fois les valeurs montrées »), `already-saved` ferme sur « Ces valeurs étaient déjà enregistrées. », relecture impossible : avis « rechargez la page », saisie conservée. Manuel : `comptes-bancaires.tex` § *Si le compte a changé entre-temps* (l. 203-211), qui renvoie à `facturation.tex` § *Une modification de la société faite entre-temps* (`sec:conflit-societe`, l. 410).

On **reprend ce motif**, sans en inventer un autre. La relecture d'un contact se fait par `getContact(id)` (`contacts.api.ts:38`, existant), non par la liste.

## Comportement voulu

Sur `409 OPTIMISTIC_LOCK_CONFLICT` à la **modification** d'un contact :

0. **Gardes de séquence.** Un jeton `editSeq` est incrémenté par un `$effect` sur `formOpen` (ouverture et fermeture, Échap et clic hors cadre compris : modèle de `resetProbes`, `:103`) ; il est capturé avec l'identifiant du contact **avant l'envoi**, revérifié **après le 409** et **après `getContact`** : périmé (formulaire fermé, ou autre contact ouvert), **rien ne s'applique**. La version s'adopte par `editing = fresh` (le contact relu), **jamais par mutation de la ligne de la liste**. La saisie se lit **après** la relecture.
1. Le formulaire **reste ouvert**, la saisie intacte ; `editConflict` est remis à `null` au départ de chaque envoi ; le bouton *Enregistrer* est actif de nouveau.
2. Kesh relit le contact (`getContact`). **Relecture impossible** (réseau, contact disparu) : avis « Conflit de version et relecture impossible — rechargez la page. », saisie et version conservées ; le clic suivant repart avec la version périmée et recevra un nouveau 409.
3. Relecture réussie, jugée champ par champ (`companyEditConflict`) :
   - **déjà enregistrées** (le contact porte déjà la saisie : la réponse du premier clic s'est perdue) : le formulaire se ferme, avis « Ces valeurs étaient déjà enregistrées. », liste relue ;
   - **type changé ailleurs** (`stored.contactType` ≠ `base.contactType`) : **pas de fusion** ; un refus simple, la saisie gardée, et un avis qui demande de recharger la page ;
   - sinon : la copie `base` et la version prennent les valeurs relues ; les champs non touchés prennent la valeur enregistrée, signalés « Repris de l'enregistrement entre-temps : … » ; les champs modifiés des deux côtés montrent « Enregistré entre-temps : … » sous le champ ; un avis de bloc dit qu'enregistrer de nouveau remplacera les valeurs nommées. **Rien n'est renvoyé tout seul** : le clic suivant part avec la version fraîche, une fois les valeurs montrées. La **liste est relue** (`loadContacts()`) après toute relecture réussie.
4. L'**archivage** garde son dialogue de conflit (rien à perdre) ; un avis propose *Recharger*, qui relit la liste.
5. **Contact archivé entre-temps : cas qui n'arrive pas par le 409.** Le serveur teste `!c.active` **avant** la version (`kesh-db/src/repositories/contacts.rs:545`, puis `:551`) et rend `ILLEGAL_STATE_TRANSITION` : le formulaire reste ouvert avec le message du serveur (« Transition d'état interdite », `error-illegal-state`, dernier `else` du `catch`). Inchangé, hors fiche.

Les champs comparés (dans l'ordre d'affichage du formulaire) : type, nom, prénom, nom de famille, client, fournisseur, e-mail, téléphone, rue, numéro, NPA, localité, pays, IDE, numéro de client, **`paymentCondition`**, langue, civilité. **Délai et texte des conditions sont couplés** (`+page.svelte:583` : le texte est envoyé `null` dès qu'un délai est renseigné ; `:1197` : le champ texte est désactivé) : **un seul champ comparé**, `paymentCondition` = `days:<nombre>` si le délai est renseigné, sinon `text:<texte rogné>`, sinon vide ; `days:` compare un **nombre** (`Number`, « 030 » = « 30 »). **En conflit, la saisie reste telle quelle dans les deux champs** (le champ texte reste actif) : ma saisie d'un texte face au délai posé par l'autre affiche « Enregistré entre-temps : 30 jours » sous *Délai*, et l'envoi suivant écrit mon texte et retire le délai, ce que l'avis a annoncé ; symétriquement sous *Conditions*. **Seul le cas « repris »** (aucun des deux touché) change les deux champs ensemble. Un type changé **par la saisie** est un champ comme un autre. Normalisations : `trim()` et vide ⇔ `null` (règle commune), pays comme `normalizeCountry`, IDE comme `normalizeIde` (`IDE_NORMALIZERS`), booléens `'true'`/`'false'`. **Valeurs de la source** : `name` vaut `''` pour une personne ; prénom, nom et civilité valent `''` pour une entreprise (le `payload` les force). **Affichage des valeurs relues** : IDE par `formatIdeNumber`, civilité et langue par leurs libellés traduits, booléens « oui »/« non », délai « N jours ».

## Variante la plus simple

**B. Un seul avis, sans valeurs.** Garder le formulaire ouvert, relire, adopter la version, dire « Ce contact a été modifié entre-temps ; vérifiez puis enregistrez de nouveau », sans comparer ni montrer. Écrite pour mémoire : elle règle la perte de saisie mais **recrée le défaut que la 34-6 a fermé** : le clic suivant, parti avec la version fraîche, écrase sans qu'on l'ait vu ce que le collègue avait écrit. L'issue demande explicitement « montrer la valeur concurrente ». **Écartée, motif de l'issue.**

**A (recommandée)** : reprise du motif ci-dessus. Pas de règle neuve : un module de champs (`contact-conflict.ts`), un branchement du `catch`, des clés i18n, une section du manuel.

## Critères d'acceptation

1. **Sur un 409 de version à la modification**, `formOpen` reste vrai, les champs gardent la saisie, le dialogue de conflit (`conflictOpen`) **ne s'ouvre pas**, `getContact` est appelé une fois avec l'identifiant du contact. Rouge sur la branche.
2. **Champ modifié des deux côtés** : sous ce champ, « Enregistré entre-temps : *valeur relue affichée* » (IDE formaté, civilité et langue traduites) ; avis de bloc ; saisie conservée. **Champ non touché mais changé ailleurs** : valeur relue, « Repris de l'enregistrement entre-temps ». **Non touché et inchangé** : rien.
3. **Conditions de paiement** : (a) je tape un texte, l'autre pose un délai : conflit sur `paymentCondition`, « Enregistré entre-temps : 30 jours » sous *Délai*, mon texte et son champ **inchangés** ; l'envoi suivant porte mon texte et un délai nul ; (b) je pose un délai, l'autre change le texte : la ligne s'affiche sous *Conditions*, mon délai reste ; (c) aucun des deux touché, l'autre change l'un : les deux champs prennent la valeur relue ensemble ; « 030 » et « 30 » ne font pas de conflit.
4. **Le clic suivant** envoie la version relue et les valeurs affichées ; **aucun envoi avant ce clic**.
5. **Déjà enregistrées** : formulaire fermé, notification « Ces valeurs étaient déjà enregistrées. », aucun nouvel envoi.
6. **Relecture en échec** : avis « relecture impossible — rechargez la page », saisie et version inchangées, bouton actif.
7. **Type changé ailleurs** (`stored` ≠ `base`) : aucune fusion, saisie gardée, avis qui demande de recharger ; un type changé par la saisie ne déclenche rien de particulier.
8. **Réponse tardive** : fermer (par le bouton **et par Échap**) le formulaire du contact A, ouvrir celui de B, la réponse 409 ou la relecture de A arrive : **B intact** (champs, version, avis) ; même chose si le formulaire est simplement fermé.
9. **Autres refus inchangés** : `IDE_ALREADY_EXISTS`, `CLIENT_NUMBER_ALREADY_EXISTS`, `ILLEGAL_STATE_TRANSITION` (contact archivé : formulaire ouvert, message du serveur) et toute autre erreur gardent leur comportement ; seul **le code** `OPTIMISTIC_LOCK_CONFLICT` déclenche la relecture (jamais le statut 409 seul).
10. **Archivage** : un 409 ouvre toujours le dialogue de conflit ; son bouton *Recharger* est traduit (clé neuve, quatre langues) et relit la liste.
11. **Second 409** : jugé contre la copie relue (`base` renouvelée) ; les champs repris ne passent pas pour « touchés » ; `editConflict` repart à `null` à chaque envoi.
12. **Valeurs vides de la source** : `name` `''` pour une personne ; prénom, nom, civilité `''` pour une entreprise ; aucun faux conflit.
13. **Avis accessibles** : région vive de l'avis de bloc présente dès l'ouverture, vide, remplie au conflit.
14. **Création** : sans version, rien ne change.
15. **Manuel** : § T5. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- [x] **T0. Reprise.** Se rebaser sur la branche de release. **Recoupements** : **#1371** (même défaut aux Articles, `products/+page.svelte`, déjà ouverte : hors story, à tracer au recoupement, aucune issue de plus) ; Epic 94 (94-3b : `contacts/+page.svelte` aux lignes des boutons *Précédent/Suivant* et du filtre *Non*, fichier commun) ; Epic 91 (91-2 : `ContactPersonsManager.svelte`, fichier distinct) ; 99-2 (même fichier, **après** cette story).
- [x] **T1. Tests rouges** (`contacts-page.test.ts` ou fichier voisin dédié `contacts-conflict-page.test.ts`, motif de `bank-accounts-conflict-page.test.ts`) : AC 1 à 13, avec **sonde positive** avant chaque assertion d'absence (par exemple « le dialogue de conflit ne s'ouvre pas » n'a de sens que si un test montre qu'il s'ouvre pour l'archivage). Le mock `i18nMsg` des tests de page **ignore ou interpole les paramètres** : vérifier, ne pas supposer. Tests purs de `contact-conflict.ts` (`contact-conflict.test.ts`) : champs, normalisations, formes canoniques.
- [x] **T2. Module `contact-conflict.ts`** (`frontend/src/lib/features/contacts/`) : `CONTACT_CONFLICT_FIELDS`, `contactConflictValues(source)`, `CONTACT_CONFLICT_NORMALIZERS`, sur le modèle de `bank-account-conflict.ts`. **Garde d'exhaustivité** : un champ ajouté sans son `case` ne compile plus (motif `:859` de la page des comptes).
- [x] **T3. Page des contacts** : à `:607-609`, sur `err.code === 'OPTIMISTIC_LOCK_CONFLICT'` à la **modification** seulement, `resolveEditConflict(editing.id)` (motif `bank-accounts:1143-1186`) ; jeton `editSeq` (ouverture, fermeture ; capturé avant l'envoi, revérifié après le 409 et après `getContact`) ; `editing = fresh` ; saisie lue après la relecture ; `loadContacts()` après une relecture réussie ;  `formBase` posée à `openEdit` ; `editConflict` posé et remis à `null` à l'ouverture, à la fermeture et au succès ; `<CompanyConflictNotice … field>` sous chaque champ comparé et l'avis de bloc **rendu en ligne** avec les clés `contact-conflict-*` (modèle `bank-accounts/+page.svelte:2023-2037`), non par `CompanyConflictNotice` sans `field`. La relecture est sous `formSubmitting` (bouton inactif pendant). `conflictOpen` ne sert plus qu'à l'archivage.
- [x] **T4. i18n, quatre langues** (fr-CH, de-CH, it-CH, en-CH) : `contact-conflict-will-replace`, `contact-conflict-merged`, `contact-conflict-already-saved`, `contact-conflict-reload-failed`, `contact-conflict-reloaded` (avis de bloc sans champ nommé), `contact-conflict-reload` (bouton *Recharger*, **LOW de la même page corrigé dans la story**, sans décision de produit) ; valeurs « oui »/« non » des booléens : `contact-conflict-yes`/`-no` (ou clés existantes si la même paire y est déjà). Les variables passent par le troisième argument d'`i18nMsg`, jamais par `.replace()`. Recompter `sitesTotal` de `i18n-keys.test.ts` depuis la source.
- [x] **T5. Manuel** (`docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, § *Contacts*, nouveau sous-paragraphe **« Si le contact a changé entre-temps »**), avec la règle numérotée et ses phrases prêtes :
  - **R1.** « Si quelqu'un a modifié le contact depuis que vous l'avez ouvert --- un autre utilisateur, ou vous-même dans un autre onglet ---, votre enregistrement est refusé et Kesh \textbf{relit le contact avant de vous laisser recommencer}~: le formulaire reste ouvert et votre saisie n'est pas perdue. »
  - **R2.** « Sous chaque champ que vous aviez modifié et qu'un autre a changé, Kesh montre la valeur \emph{enregistrée entre-temps}~; enregistrer de nouveau la remplacera. Les champs que vous n'aviez pas touchés prennent la valeur enregistrée, signalée par «~Repris de l'enregistrement entre-temps~». Kesh ne renvoie rien tout seul. »
  - **R3.** « Si le contact porte déjà vos valeurs (la réponse à votre premier clic s'est perdue), le formulaire se ferme sur «~Ces valeurs étaient déjà enregistrées.~» »
  - **R4.** « Si la relecture est impossible, l'avis demande de recharger la page et votre saisie reste à l'écran. »
  - **R5.** « Un contact \textbf{archivé} entre-temps ne se modifie plus~: le formulaire reste ouvert et affiche «~Transition d'état interdite~». »
  - **R6.** « À l'\textbf{archivage}, un conflit de version affiche un avis qui propose \emph{Recharger}~; \emph{Recharger} relit la liste. »
  - **R8.** « Quand le conflit ne nomme aucun champ, l'avis dit seulement que le contact a été relu~: enregistrez de nouveau. »
  - **R9.** « L'identifiant d'entreprise s'affiche avec ses points, la civilité et la langue par leur libellé, les cases par «~oui~» ou «~non~», le délai par «~N jours~». »
  - **R7.** « Si le type du contact (entreprise ou personne) a changé entre-temps, Kesh ne fusionne rien~: votre saisie reste à l'écran et l'avis demande de recharger la page. »
  - Renvoi à `\S\ref{sec:conflit-societe}` comme `comptes-bancaires.tex`. Aucun PDF commité ; **PDF aplati avant de greper** pour les passes de revue.
- [x] **T6. Propagation** (grep de la valeur) : `OPTIMISTIC_LOCK_CONFLICT` et `conflictOpen` dans `routes/(app)/contacts`, les clés neuves de T4, une à une, dans les quatre catalogues (`contact-conflict-title` et `-body` y sont déjà), `Recharger` en dur dans `frontend/src` (les autres sites sont **hors fiche**, à tracer en un LOW si hors périmètre), E2E `contacts.spec.ts` (aucun test ne s'appuie sur la fermeture du formulaire au conflit : à prouver par le grep).
- [x] **T7. Mutations** (chacune nommée, rougit au moins un test nommé) : M1 retirer `formOpen` maintenu (revenir à `formOpen = false`) ; M2 déclencher sur le statut 409 au lieu du code ; M3 ne pas adopter la version relue ; M4 renvoyer d'office après la relecture ; M5 inverser fusion et conflit (un champ touché écrasé) ; M6 omettre la normalisation de l'IDE ou du pays ; M7 retirer `already-saved` ; **M8** retirer la revérification de `editSeq` après `getContact` (réponse tardive) ; **M9** comparer délai et texte comme deux champs indépendants ; **M10** adopter la version par mutation de la ligne de la liste ; **M11** fusionner malgré un type changé ailleurs ; **M12** ne pas remettre `editConflict` à `null` à l'envoi ; **M13** omettre `loadContacts()` après la relecture ; **M14** ignorer l'échec de la relecture ; **M15** laisser les valeurs vides de la source (`name` d'une personne, prénom, nom et civilité d'une entreprise) à `null`. Restaurer par `git checkout` puis `touch` (binaire périmé).
- [x] **T8. Recette visuelle** (thème clair, base de démonstration, données inventées, captures hors dépôt dans `kesh-gate-logs/e99/99-1/`, jointes au Dev Agent Record et au prompt de la revue de code) : (1) formulaire après conflit : un champ en conflit, un champ repris, l'avis de bloc ; (2) « déjà enregistrées » ; (3) relecture impossible ; (4) dialogue de conflit d'archivage avec son bouton traduit, en fr et en une autre langue.
- [ ] **T9. Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` par `scripts/mem-guard.sh` ; pas de gate Rust ; manuel modifié : `cargo test -p kesh-api --test textes_coherents` ; E2E : `contacts.spec.ts` et ses voisins ; gate complet et E2E complet sur le serveur d'exécution.
- [ ] **T10. Validation** puis revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (v0.27.0)

> **Contacts** ([#1370](https://github.com/guycorbaz/kesh/issues/1370)) : quand un contact a été modifié ailleurs pendant que vous le modifiez, le formulaire reste ouvert avec votre saisie ; Kesh relit le contact et montre sous chaque champ la valeur enregistrée entre-temps, sans rien renvoyer tout seul. Le bouton *Recharger* du dialogue d'archivage est traduit.

*Aucune migration ; aucun changement de l'API.*

## Angles morts assumés

- **Deux enregistrements dans la même seconde** et autres cas rares de simultanéité : ils se jugent par la version, comme aujourd'hui ; le manuel dit la règle en une phrase, rien de plus.
- **Contrôles de doublon** (IDE, nom) : ils ne se relancent pas après une reprise de valeurs ; le serveur reste juge.
- **Archivage entre le 409 et la relecture** : la relecture montre un contact archivé ; le clic suivant reçoit `ILLEGAL_STATE_TRANSITION` et son message, formulaire ouvert. Pas de traitement de plus.
- **`Recharger` en dur ailleurs** : `frontend/src/lib/components/invoices/InvoiceForm.svelte:1477` (même forme) : hors story, à tracer par le nettoyage ; aucun autre site sous cette forme.
- **Les personnes de contact** : pas d'édition à l'écran, donc pas de conflit ; si une édition y est ajoutée un jour, elle reprendra le motif.
- **Le type qui change entre-temps** n'est pas fusionné : refus simple (R7), pas de reprise champ par champ.
- **Refus tardif qui réapparaît** : même contact rouvert, saisie retapée à l'identique de l'envoi périmé : le refus tardif de cet envoi peut s'afficher (revue P2, L-b). Aucune donnée touchée ; non codé, pas de manuel.
- **Champ masqué par le type saisi** : si l'utilisateur a changé le type, la ligne « Enregistré entre-temps » d'un champ que le nouveau type ne montre pas (civilité, nom) n'apparaît sous aucun champ ; l'avis de bloc la compte (revue P1, L2 ; manuel R492).

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/contacts/+page.svelte` ; `frontend/src/lib/features/contacts/contact-conflict.ts` (neuf) ; catalogues i18n (quatre langues) ; manuel `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`. Réutilisés sans modification : `features/settings/company-conflict.ts`, `CompanyConflictNotice.svelte`. Tests : `contact-conflict.test.ts` (neuf), `contacts-conflict-page.test.ts` (neuf) ; `i18n-keys.test.ts` (compteur). **Un seul module de production** : `frontend/src/lib/features/contacts` avec sa page (plus les catalogues). **Aucun fichier Rust, aucune migration.**

## Questions au Project Lead

Aucune. L'issue demande « garder la saisie, relire, montrer la valeur concurrente », et le motif existe.

## Dev Agent Record

*Développement du 2026-12-09 (agent de développement, Sonnet 5.5, pour l'orchestrateur), worktree `kesh-99-1`, branche `story/99-1-contact-conflit-saisie-gardee`. Ni Rust, ni migration, ni changement de l'API.*

### Commits (du plus ancien au plus récent)

| Commit | Contenu |
|---|---|
| `279f42da5` | **Rouge** : squelette de `contact-conflict.ts` (API sans règle), `contact-conflict.test.ts` (12 tests) et `contacts-conflict-page.test.ts` (29 tests). Au rouge : 10 tests purs sur 12, 24 tests de page sur 29 ; les 5 verts sont les gardes d'absence des autres refus (AC1 « code », AC9 ×3, AC14), voulus verts. Chaque rouge vient de l'absence du comportement (formulaire fermé par le `catch`, `getContact` jamais appelé, `data-testid` de conflit absents), jamais d'une erreur de montage. |
| `da78f945d` | **Correctif** : `contact-conflict.ts`, branchement de `+page.svelte`, 11 clés i18n × 4 langues, `sitesTotal` 4314 → 4331. |
| `a709831cf` | Manuel (R480 à R491), test de la réponse tardive d'un formulaire rouvert (M-seq), retrait d'un test de la ligne de liste (M10, voir plus bas). |
| `bbef9e8a9` | **Dernier commit de code de production** : `getContact(id, call?)` et relecture sans rejeu (`retry: false`). |
| `ce6035803` | Cas E2E : bouton visé par `data-testid` (garde KF-043 de `e2e-selecteurs-traduits.test.ts`, rouge au premier gate). Aucun code de production. |

### Ce qui a été fait

- **`frontend/src/lib/features/contacts/contact-conflict.ts`** (neuf) : `CONTACT_CONFLICT_FIELDS` (18 champs, ordre du formulaire), `contactEditSourceOf`, `contactConflictValues`, `CONTACT_CONFLICT_NORMALIZERS` (pays, IDE, conditions de paiement), `paymentConditionOf`. Valeurs vides de la source (raison sociale d'une personne ; prénom, nom, civilité d'une entreprise) à `''` des deux côtés ; `paymentCondition` = `days:<n>` / `text:<texte>` / `''`, le délai comparé comme un nombre.
- **`+page.svelte`** : sur `OPTIMISTIC_LOCK_CONFLICT` à la modification (le code, jamais le statut), `resolveEditConflict(sent, seq)` ; jeton `editSeq` incrémenté par un `$effect` sur `formOpen` (ouverture, fermeture, Échap), capturé avant l'envoi, revérifié après le 409 et après `getContact`, avec l'identifiant du contact ; `editing = fresh` ; saisie lue après la relecture ; `already-saved` jugé avant le type changé ; type changé ailleurs : refus simple (`contact-conflict-type-changed`), sans fusion ni adoption de version ; `loadContacts()` après toute relecture réussie ; `editConflict` remis à `null` à l'envoi, à l'ouverture et à la fermeture ; `<CompanyConflictNotice … field>` sous chaque champ comparé (snippet `conflictLine`), avis de bloc rendu en ligne dans une région vive présente dès l'ouverture ; la ligne de `paymentCondition` se pose sous *Délai* si la valeur enregistrée est un délai, sous *Conditions* sinon ; garde d'exhaustivité `never` dans `adoptStoredField`. `conflictOpen` ne sert plus qu'à l'archivage, dont le bouton est traduit (`contact-conflict-reload`).
- **Catalogues** (fr-CH, de-CH, it-CH, en-CH) : onze clés `contact-conflict-*`. Allemand de Suisse : aucun `ß` (grep sur le diff : 0).
- **Manuel** `carnet-d-adresses.tex`, sous-sous-section « Si le contact a changé entre-temps » (`\label{sec:conflit-contact}`), règles R480 à R492 (13). `scripts/langage-clair.py mesure --lignes 67-87` : plus longue 23 mots, 0 au-dessus du seuil, 0 paragraphe de plus de 5 phrases. Aucun PDF commité.
- **E2E** `contacts.spec.ts` : un cas neuf (un contact modifié par l'API pendant sa modification : le formulaire reste ouvert, `contact-conflict-merged-email` nomme la valeur, le second clic enregistre, relecture après rechargement).

### Écarts à la fiche (déclarés)

1. **Trois clés i18n de plus que T4** : `contact-conflict-type-changed` (R488 demande un avis au refus de fusion, la fiche ne lui donnait pas de clé), `contact-conflict-days` et `contact-conflict-days-one` (« N jours » / « 1 jour », sans pluriel Fluent côté client). `contact-conflict-yes`/`-no` créées (la paire existante est `bank-accounts-conflict-*`, hors du préfixe de la page).
2. **`getContact(id, call?)` et `retry: false`** (`contacts.api.ts`, même module) : sans cela, une relecture qui échoue par le réseau est rejouée ~14 s, le bouton restant inactif (vu à la première prise de vue). **`retry: false` n'évite que le rejeu** : `fetchWithRetry` allume le bandeau « service dégradé » au premier échec réseau, quel que soit `retry` (revue P1, L1 ; JSDoc corrigée). Motif de la 34-8. Le test d'AC1 vérifie l'appel `getContact(1, { retry: false })` ; M16 le rougit.
3. **Manuel : douze règles au lieu de neuf, treize avec R492 (revue P1).** R480 à R488 sont les R1 à R9 de la fiche, dans l'ordre de la liste ; R489 (délai et texte : un seul champ, sous *Délai* ou *Conditions*), R490 (deux enregistrements presque simultanés se jugent par la version) et R491 (les avertissements de doublon ne se relancent pas) écrivent des angles morts que la fiche demandait de dire au manuel ou que la règle « toute règle visible » impose. R480 à R491 : aucun marqueur `% R48x`/`% R49x` sur aucune branche locale ou distante (`git grep -I` sur 747 refs), plus haut marqueur relevé R468 sur les branches et R474 dans les worktrees ; la 98-4 porte R474.
4. **Les tests rouges ont été corrigés après le commit rouge sur un point de test** : l'appel `relecture.resolve` (le helper rend `resoudre`) ne se voyait pas au rouge, la page échouant plus tôt. Corrigé au vert.
5. **Mutations** : voir le tableau ; M10 d'abord déclarée équivalente, corrigée à la revue P1 (tuée) ; M-seq, M16 et M-L3a à c sont des mutations ajoutées ; M-L3b tuée à la revue P2.
6. **Message d'archivage** : l'avis qui « propose Recharger » est le dialogue existant (titre, texte, bouton) ; rien d'ajouté, seul le bouton est traduit.

### Mutations (T7)

Chaque mutation appliquée au fichier, `vitest run` des deux fichiers de la story (49 tests : 12 + 37), puis `git checkout --` du fichier et `touch` (binaire périmé). Journal : `kesh-gate-logs/s99-1/mutations.log` et `mut-m16.log`.

| M | Mutation | Tests rougis |
|---|---|---|
| M1 | revenir à `formOpen = false; conflictOpen = true` | 26 |
| M2 | déclencher sur le statut 409 | 4 (IDE, numéro de client, archivé, autre code) |
| M3 | ne pas adopter la version relue | 3 |
| M4 | renvoyer d'office après la relecture | 13 |
| M5 | inverser fusion et conflit (`conflict.changed` adopté) | 8 |
| M6a / M6b | sans la normalisation de l'IDE / du pays | 2 / 1 (tests purs) |
| M7 | retirer `already-saved` | 3 |
| M8 | retirer la revérification après `getContact` | 3 |
| M9 | ne comparer que le délai (conditions comme deux champs) | 3 |
| **M10** | adopter la version par la ligne (`sent.version = …`) | 1 — **non équivalente** (revue P1, M1) : `editing = c` est le proxy de la ligne de la liste ; si `loadContacts` échoue, rouvrir la ligne repart à la version relue sous des champs périmés. Test : liste illisible avant le conflit, fermer, rouvrir, enregistrer : version de la liste attendue. Mon premier test relisait la liste avec succès et ne prouvait rien |
| M11 | fusionner malgré un type changé ailleurs | 1 |
| M12 | ne pas remettre `editConflict` à `null` à l'envoi | 1 |
| M13 | omettre `loadContacts()` après la relecture | 1 |
| M14 | ignorer l'échec de la relecture | 1 |
| M15 / M15b | valeurs vides de la source laissées (nom, prénom, nom de famille / civilité) | 3 / 3 |
| M16 | relecture avec rejeu (sans `retry: false`) | 1 |
| M-seq | retirer `editSeq++` du `$effect` | 2 (fermer A puis le rouvrir ; succès de A après l'ouverture de B) |
| M-L3a | retirer la garde `editSeq` du succès d'un envoi | 1 |
| M-L3b | retirer la garde `editSeq` des refus d'un envoi | 1 (revue P2, L-a : refus IDE tardif de A pendant que B affiche son avertissement préventif ; `formErrorShown` masquait l'erreur, mais `ideHolder = null` effaçait l'avertissement) |
| M-L3c | retirer la remise à zéro de `formSubmitting` à l'ouverture/fermeture | 17 |

### Recette visuelle (T8)

`kesh-gate-logs/s99-1/avant-apres.html` (hors dépôt) : quatre états, avant (commit `c3c55a372`, build séparé de l'arbre `git archive`) et après (tête), en français puis en allemand, 1280 × 1950 px, thème clair, contacts inventés (base `kesh_99_1`, port 3991, binaire de la 98-4 inchangé). États : formulaire après conflit (un champ en conflit, un repris, avis de bloc), « déjà enregistrées » (notification), relecture impossible (la lecture du contact répond 404), dialogue de conflit d'archivage. Les images ont été regardées une à une : le formulaire reste ouvert, les deux lignes sont sous leur champ, l'avis de bloc se lit sans défiler à cette hauteur ; en allemand, `Neu laden` remplace le `Recharger` resté français avant. Dans un écran de 900 px de haut, le formulaire défile (comportement existant du dialogue) et l'avis de bloc est en bas.

### Revue P1 : remédiation (L3 comprise)

L3 : le succès et les refus d'un envoi vérifient `editSeq` ; un envoi périmé ne ferme ni ne marque le formulaire ouvert (le succès relit la liste, le refus est annoncé). **`formSubmitting` est partagé** : sans remise à zéro, B restait grisé tant que l'envoi de A était en vol ; une ligne dans l'effet de `formOpen`, et le `finally` d'un envoi périmé ne le touche plus (M-L3c). Chaque défaut a son test rouge d'abord (le succès de A fermait B ; B grisé), M-L3b non prouvée (voir tableau).

### Gates (frontend), au dernier commit (`ce6035803`)

Chaque commande sous `flock .gate-front.lock` et `scripts/mem-guard.sh`, journaux dans `kesh-gate-logs/s99-1/gate-*.log` :

- `npm run check` : 5686 fichiers, **0 erreur**, 30 avertissements (les mêmes qu'avant la story : 4 fichiers qui n'en font pas partie) ;
- `npm run lint-i18n-ownership` : sortie 0 ;
- `npm run test:unit` : **426 fichiers, 7490 tests, tous verts** au dernier commit de code (revue P2 ; 7485 avant la remédiation P1) (dont 12 + 37 de la story : `contact-conflict.test.ts` et `contacts-conflict-page.test.ts`) ; un premier passage avait rougi `e2e-selecteurs-traduits.test.ts` (deux `getByRole('button', { name: 'Enregistrer' })` du cas E2E), corrigé au commit `ce6035803` ;
- `npm run build` : vert ;
- **E2E ciblé** (backend d'essai, base `kesh_99_1`, port 3991, binaire de la 98-4, build de la tête, `LANG=fr_CH.UTF-8`, `KESH_TEST_MODE=true` des deux côtés) : `contacts`, `contact-client-number`, `contact-duplicate-probe`, `contact-persons-delete`, `company-contact-details`, `invoice-contact-tardif` : **24 passés, 2 sautés** (les deux `test.skip` anciens de `contacts.spec.ts`, « filtre combinés » et « pagination »). Le cas neuf passe ; il **rougit sur le build d'avant** (`c3c55a372`) : `contact-conflict-merged-email` introuvable.

**Non joués** (l'orchestrateur les lance) : tout `cargo` (fmt, clippy, tests, nextest), `cargo test -p kesh-api --test textes_coherents` (le manuel est modifié), le gate complet et l'E2E complet. Le manuel n'a pas été compilé (`make fr` non lancé) : les PDF ne sont pas régénérés, aucun n'est dans le diff.

### File List

- `frontend/src/lib/features/contacts/contact-conflict.ts` (neuf)
- `frontend/src/lib/features/contacts/contact-conflict.test.ts` (neuf)
- `frontend/src/lib/features/contacts/contacts.api.ts`
- `frontend/src/routes/(app)/contacts/+page.svelte`
- `frontend/src/routes/(app)/contacts/contacts-conflict-page.test.ts` (neuf)
- `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`)
- `frontend/tests/e2e/contacts.spec.ts`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
- `_bmad-output/implementation-artifacts/99-1-contact-conflit-saisie-gardee.md`, `99-1-review-prompt-p1.md`, `sprint-status.yaml`

## Change Log

- 2026-12-09 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted` : motif de la 34-6 et de la 73-1a repris ; variante B (avis seul) écartée ; personnes de contact sans le défaut ; validation P1 à lancer (`99-1-validation-prompt-p1.md`).
- 2026-12-09 — Validation P1 (Opus 5.5, 0 CRITICAL / 0 HIGH / 3 MEDIUM / 6 LOW), remédiée en un lot, chaque prémisse relue au code : M1 (« archivé entre-temps » n'arrive pas par le 409 : `!c.active` testé avant la version, `contacts.rs:545` puis `:551` ; comportement, AC, capture et Q1 retirés, R5 au texte de `error-illegal-state`, angle mort écrit) ; M2 (délai et texte couplés, `+page.svelte:583` et `:1197` : un seul champ `paymentCondition`) ; M3 (jeton `editSeq`, `editing = fresh`, saisie lue après la relecture, M8) ; L1 type différent = refus simple ; L2 valeurs vides de la source ; L3 affichage des valeurs relues ; L4 `editConflict` remis à `null` à chaque envoi ; L5 `loadContacts()` après relecture réussie ; L6 R6 propose *Recharger*. #1371 (Articles) ajoutée aux recoupements. Motif existant gardé (avis sous les champs). Validation P2 (Sonnet) à lancer : `99-1-validation-prompt-p2.md`.
- 2026-12-09 — Validation P2 (Sonnet 5.5, 0/0/1/7), remédiée en un lot : M1 (AC 3 contradictoire, **défaut né de la rédaction de la remédiation M2 de la P1** : variante simple retenue, la saisie reste telle quelle dans les deux champs en conflit, seul « repris » les change ensemble) ; L1 refus de fusion sur `stored` ≠ `base` seulement ; L2 avis de bloc en ligne ; L3 R8, R9 et `Number` pour `days:` ; L4 `editSeq` par `$effect` sur `formOpen`, Échap testé ; L5 angle mort des doublons ; L6 M12 à M15 ; L7 `frontend/src/lib/components/invoices/InvoiceForm.svelte:1477` lu : même forme, hors story. Passe P3 ciblée (Haiku) sur ce commit : `99-1-validation-prompt-p3-ciblee.md`.
- 2026-12-09 — **Validation P3 ciblée** (Haiku, commit `a13652471`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, corrigés par l'orchestrateur et contrôlés par `grep` : « déjà enregistrées » se juge avant le changement de type, comme `company-conflict.ts` ; T6 nomme les clés. **Validation terminée** (0/0/3/6 Opus, 0/0/1/7 Sonnet, 0/0/0/2 Haiku).
- 2026-12-09 — **Développement terminé** (Sonnet 5.5) : 5 commits, dernier commit de code de production `bbef9e8a9` (relecture sans rejeu), dernier commit `ce6035803` (E2E, `data-testid`). Rouge `279f42da5` (10 + 24 tests rouges), correctif `da78f945d`. Mutations M1 à M16 et M-seq : 17 tuées, M10 équivalente (expliquée). Gates frontend verts au dernier commit (7485 tests, check 0 erreur, build, lint-i18n), E2E ciblé 24 passés. Écarts : trois clés de plus, `getContact(id, call?)` avec `retry: false`, douze règles du manuel (R480 à R491). Cargo, `textes_coherents`, gate complet et E2E complet non joués. Revue de code P1 à lancer : `99-1-review-prompt-p1.md` (Opus).
- 2026-12-09 — **Revue de code P1** (Opus) : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 2 LOW + 1 LOW entré par l'orchestrateur, remédiés en un lot, chaque prémisse relue au code : M1 (M10 non équivalente, test rouge puis tué), L1 (JSDoc et écart 2 : `retry: false` ne retire pas le bandeau), L2 (angle mort et R492), L3 (envois périmés gardés par `editSeq`, `formSubmitting`). Prompt de la P2 complète (Sonnet) : `99-1-review-prompt-p2.md`.
- 2026-12-09 — **Revue de code P2** (Sonnet) : 0 / 0 / 0 / 2 LOW, remédiés en un lot : L-a (M-L3b tuable : test rouge sous la mutation, « défensive » retiré), L-b (angle mort écrit). Chiffres recomptés depuis la source : 12 + 37 = 49 tests de la story, 7490 tests au gate (check 0, test:unit vert), 13 règles R480 à R492, 12 commits depuis `c3c55a372`, celui-ci compris. Passe ciblée Haiku : `99-1-review-prompt-p3-ciblee.md`.
- 2026-12-09 — **Revue de code terminée et story close.** Revue P1 (Opus, 0/0/1/3), P2 (Sonnet, 0/0/0/2, passe complète après une première moitié ciblée), P3 ciblée (Haiku, 0/0/0/0). Gate complet sur le serveur d'exécution à la tête `4be5bbc03` (journal `idefix/20261209-052735-story_99-1-contact-conflit-saisie-gardee-tout`) : `gate-ci` 7580 passés, 0 échec ; frontend vert ; E2E 687 passés, 23 ignorés, 9 échecs : les 7 de la KF-029 et deux de pollution, `fx-entries.spec.ts:457` (attente d'un PUT dépassée) et `reconciliation-cancel.spec.ts:234` (relevé de la fixture trouvé vide). Ces deux fichiers, rejoués seuls sur la même tête (station, journal `s99-1/tri-pollution.log`), passent en entier : 14 passés, 0 échec.
