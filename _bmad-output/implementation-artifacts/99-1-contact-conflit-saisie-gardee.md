# Story 99-1-contact-conflit-saisie-gardee : un conflit de version à la modification d'un contact garde la saisie, relit le contact et montre les valeurs enregistrées entre-temps

Status: drafted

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

1. Le formulaire **reste ouvert**, la saisie intacte ; le bouton *Enregistrer* est actif de nouveau.
2. Kesh relit le contact (`getContact`). **Relecture impossible** (réseau, contact disparu) : avis « Conflit de version et relecture impossible — rechargez la page. », saisie et version conservées ; le clic suivant repart avec la version périmée et recevra un nouveau 409.
3. Relecture réussie, jugée champ par champ (`companyEditConflict`) :
   - **déjà enregistrées** (le contact porte déjà la saisie : la réponse du premier clic s'est perdue) : le formulaire se ferme, avis « Ces valeurs étaient déjà enregistrées. », liste relue ;
   - sinon : la copie `base` et la version prennent les valeurs relues ; les champs que l'utilisateur n'avait pas touchés prennent la valeur enregistrée, signalés « Repris de l'enregistrement entre-temps : … » ; les champs modifiés des deux côtés montrent « Enregistré entre-temps : … » sous le champ ; un avis de bloc dit que enregistrer de nouveau remplacera les valeurs nommées. **Rien n'est renvoyé tout seul** : le clic suivant part avec la version fraîche, une fois les valeurs montrées.
4. **Contact archivé entre-temps** (la relecture le montre `active = false`) : le formulaire se ferme sur l'avis du refus habituel (« Contact archivé — modification interdite », clé `contact-error-archived-no-modify`, existante) et la liste est relue, comme le fait déjà l'archivage (`:661-666`).
5. L'**archivage** garde son dialogue de conflit actuel (rien à perdre).

Les champs comparés (dans l'ordre d'affichage du formulaire) : type, nom, prénom, nom de famille, client, fournisseur, e-mail, téléphone, rue, numéro, NPA, localité, pays, IDE, numéro de client, conditions de paiement (texte), délai en jours, langue, civilité. Normalisations : `trim()` et vide ⇔ `null` (règle commune), pays comme `normalizeCountry`, IDE comme `normalizeIde` (`IDE_NORMALIZERS`), booléens en `'true'`/`'false'` (forme canonique de `bank-account-conflict.ts`).

## Variante la plus simple

**B. Un seul avis, sans valeurs.** Garder le formulaire ouvert, relire, adopter la version, dire « Ce contact a été modifié entre-temps ; vérifiez puis enregistrez de nouveau », sans comparer ni montrer. Écrite pour mémoire : elle règle la perte de saisie mais **recrée le défaut que la 34-6 a fermé** : le clic suivant, parti avec la version fraîche, écrase sans qu'on l'ait vu ce que le collègue avait écrit. L'issue demande explicitement « montrer la valeur concurrente ». **Écartée, motif de l'issue.**

**A (recommandée)** : reprise du motif ci-dessus. Pas de règle neuve : un module de champs (`contact-conflict.ts`), un branchement du `catch`, des clés i18n, une section du manuel.

## Critères d'acceptation

1. **Sur un 409 de version à la modification**, `formOpen` reste vrai, les champs gardent la saisie, le dialogue de conflit (`conflictOpen`) **ne s'ouvre pas**, `getContact` est appelé une fois avec l'identifiant du contact. Rouge sur la branche.
2. **Champ modifié des deux côtés** : sous ce champ, « Enregistré entre-temps : *valeur relue* » ; l'avis de bloc nomme le remplacement ; la saisie reste dans le champ. **Champ non touché mais changé ailleurs** : il prend la valeur relue, « Repris de l'enregistrement entre-temps ». **Champ non touché et inchangé** : rien.
3. **Le clic suivant** envoie la version relue (`version: <relue>`) et les valeurs affichées ; **aucun envoi n'a lieu avant ce clic**.
4. **Déjà enregistrées** : formulaire fermé, notification « Ces valeurs étaient déjà enregistrées. », aucun nouvel envoi.
5. **Relecture en échec** : avis « relecture impossible — rechargez la page », saisie et version inchangées, bouton actif.
6. **Contact archivé entre-temps** : formulaire fermé sur « Contact archivé — modification interdite », liste relue.
7. **Autres refus inchangés** : `IDE_ALREADY_EXISTS`, `CLIENT_NUMBER_ALREADY_EXISTS`, `ILLEGAL_STATE_TRANSITION` et toute autre erreur gardent leur comportement ; seul **le code** `OPTIMISTIC_LOCK_CONFLICT` déclenche la relecture (jamais le statut 409 seul).
8. **Archivage** : un 409 ouvre toujours le dialogue de conflit ; son bouton *Recharger* est traduit (clé neuve, quatre langues).
9. **Un second 409** après la relecture se juge contre la copie relue (`base` renouvelée) : les champs repris ne passent pas pour « touchés ».
10. **Avis accessibles** : la région vive de l'avis de bloc existe dès l'ouverture de l'édition, vide, et reçoit son texte au conflit (motif de `CompanyConflictNotice`).
11. **Création** : un contact qu'on crée n'a pas de version, rien ne change.
12. **Manuel** : § T5. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- **T0. Reprise.** Se rebaser sur la branche de release. **Recoupements** : Epic 94 (94-3b : `contacts/+page.svelte` aux lignes des boutons *Précédent/Suivant* et du filtre *Non*, fichier commun) ; Epic 91 (91-2 : `ContactPersonsManager.svelte`, fichier distinct) ; 99-2 (même fichier, **après** cette story).
- **T1. Tests rouges** (`contacts-page.test.ts` ou fichier voisin dédié `contacts-conflict-page.test.ts`, motif de `bank-accounts-conflict-page.test.ts`) : AC 1 à 9, avec **sonde positive** avant chaque assertion d'absence (par exemple « le dialogue de conflit ne s'ouvre pas » n'a de sens que si un test montre qu'il s'ouvre pour l'archivage). Le mock `i18nMsg` des tests de page **ignore ou interpole les paramètres** : vérifier, ne pas supposer. Tests purs de `contact-conflict.ts` (`contact-conflict.test.ts`) : champs, normalisations, formes canoniques.
- **T2. Module `contact-conflict.ts`** (`frontend/src/lib/features/contacts/`) : `CONTACT_CONFLICT_FIELDS`, `contactConflictValues(source)`, `CONTACT_CONFLICT_NORMALIZERS`, sur le modèle de `bank-account-conflict.ts`. **Garde d'exhaustivité** : un champ ajouté sans son `case` ne compile plus (motif `:859` de la page des comptes).
- **T3. Page des contacts** : à `:607-609`, sur `err.code === 'OPTIMISTIC_LOCK_CONFLICT'` à la **modification** seulement, `resolveEditConflict(editing.id)` (motif `bank-accounts:1143-1186`) ; `formBase` posée à `openEdit` ; `editConflict` posé et remis à `null` à l'ouverture, à la fermeture et au succès ; `<CompanyConflictNotice … field>` sous chaque champ comparé et l'avis de bloc au-dessus du bouton. La relecture est sous `formSubmitting` (bouton inactif pendant). `conflictOpen` ne sert plus qu'à l'archivage.
- **T4. i18n, quatre langues** (fr-CH, de-CH, it-CH, en-CH) : `contact-conflict-will-replace`, `contact-conflict-merged`, `contact-conflict-already-saved`, `contact-conflict-reload-failed`, `contact-conflict-reloaded` (avis de bloc sans champ nommé), `contact-conflict-reload` (bouton *Recharger*, **LOW de la même page corrigé dans la story**, sans décision de produit) ; valeurs « oui »/« non » des booléens : `contact-conflict-yes`/`-no` (ou clés existantes si la même paire y est déjà). Les variables passent par le troisième argument d'`i18nMsg`, jamais par `.replace()`. Recompter `sitesTotal` de `i18n-keys.test.ts` depuis la source.
- **T5. Manuel** (`docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, § *Contacts*, nouveau sous-paragraphe **« Si le contact a changé entre-temps »**), avec la règle numérotée et ses phrases prêtes :
  - **R1.** « Si quelqu'un a modifié le contact depuis que vous l'avez ouvert --- un autre utilisateur, ou vous-même dans un autre onglet ---, votre enregistrement est refusé et Kesh \textbf{relit le contact avant de vous laisser recommencer}~: le formulaire reste ouvert et votre saisie n'est pas perdue. »
  - **R2.** « Sous chaque champ que vous aviez modifié et qu'un autre a changé, Kesh montre la valeur \emph{enregistrée entre-temps}~; enregistrer de nouveau la remplacera. Les champs que vous n'aviez pas touchés prennent la valeur enregistrée, signalée par «~Repris de l'enregistrement entre-temps~». Kesh ne renvoie rien tout seul. »
  - **R3.** « Si le contact porte déjà vos valeurs (la réponse à votre premier clic s'est perdue), le formulaire se ferme sur «~Ces valeurs étaient déjà enregistrées.~» »
  - **R4.** « Si la relecture est impossible, l'avis demande de recharger la page et votre saisie reste à l'écran. »
  - **R5.** « Si le contact a été archivé entre-temps, le formulaire se ferme sur «~Contact archivé --- modification interdite~». »
  - **R6.** « À l'\textbf{archivage}, un conflit de version affiche un avis et recharge la liste~; il n'y a pas de saisie à conserver. »
  - Renvoi à `\S\ref{sec:conflit-societe}` comme `comptes-bancaires.tex`. Aucun PDF commité ; **PDF aplati avant de greper** pour les passes de revue.
- **T6. Propagation** (grep de la valeur) : `OPTIMISTIC_LOCK_CONFLICT` et `conflictOpen` dans `routes/(app)/contacts`, `contact-conflict-` dans les quatre catalogues, `Recharger` en dur dans `frontend/src` (les autres sites sont **hors fiche**, à tracer en un LOW si hors périmètre), E2E `contacts.spec.ts` (aucun test ne s'appuie sur la fermeture du formulaire au conflit : à prouver par le grep).
- **T7. Mutations** (chacune nommée, rougit au moins un test nommé) : M1 retirer `formOpen` maintenu (revenir à `formOpen = false`) ; M2 déclencher sur le statut 409 au lieu du code ; M3 ne pas adopter la version relue ; M4 renvoyer d'office après la relecture ; M5 inverser fusion et conflit (un champ touché écrasé) ; M6 omettre la normalisation de l'IDE ou du pays ; M7 retirer `already-saved`. Restaurer par `git checkout` puis `touch` (binaire périmé).
- **T8. Recette visuelle** (thème clair, base de démonstration, données inventées, captures hors dépôt dans `kesh-gate-logs/e99/99-1/`, jointes au Dev Agent Record et au prompt de la revue de code) : (1) formulaire après conflit : un champ en conflit, un champ repris, l'avis de bloc ; (2) « déjà enregistrées » ; (3) relecture impossible ; (4) contact archivé entre-temps ; (5) dialogue de conflit d'archivage avec son bouton traduit, en fr et en une autre langue.
- **T9. Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` par `scripts/mem-guard.sh` ; pas de gate Rust ; manuel modifié : `cargo test -p kesh-api --test textes_coherents` ; E2E : `contacts.spec.ts` et ses voisins ; gate complet et E2E complet sur le serveur d'exécution.
- **T10. Validation** puis revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (v0.27.0)

> **Contacts** ([#1370](https://github.com/guycorbaz/kesh/issues/1370)) : quand un contact a été modifié ailleurs pendant que vous le modifiez, le formulaire reste ouvert avec votre saisie ; Kesh relit le contact et montre sous chaque champ la valeur enregistrée entre-temps, sans rien renvoyer tout seul. Le bouton *Recharger* du dialogue d'archivage est traduit.

*Aucune migration ; aucun changement de l'API.*

## Angles morts assumés

- **Deux enregistrements dans la même seconde** et autres cas rares de simultanéité : ils se jugent par la version, comme aujourd'hui ; le manuel dit la règle en une phrase, rien de plus.
- **Un contact dont le type change entre-temps** (Entreprise devenue Personne) : le champ « type » entre dans la comparaison comme les autres ; aucun traitement particulier.
- **Les personnes de contact** : pas d'édition à l'écran, donc pas de conflit ; si une édition y est ajoutée un jour, elle reprendra le motif.
- **La liste des contacts** n'est pas relue à chaque champ repris : elle l'est à la fermeture du formulaire.

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/contacts/+page.svelte` ; `frontend/src/lib/features/contacts/contact-conflict.ts` (neuf) ; catalogues i18n (quatre langues) ; manuel `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`. Réutilisés sans modification : `features/settings/company-conflict.ts`, `CompanyConflictNotice.svelte`. Tests : `contact-conflict.test.ts` (neuf), `contacts-conflict-page.test.ts` (neuf) ; `i18n-keys.test.ts` (compteur). **Un seul module de production** : `frontend/src/lib/features/contacts` avec sa page (plus les catalogues). **Aucun fichier Rust, aucune migration.**

## Questions au Project Lead

Aucune décision de produit ne manque : l'issue demande « garder la saisie, relire, montrer la valeur concurrente », et le motif existe. **Une seule précision, défaut recommandé** : **Q1.** Le contact archivé entre-temps referme-t-il le formulaire (défaut, comme les comptes bancaires) ou garde-t-il la saisie en lecture seule ? Défaut : refermer ; la saisie d'un contact qu'on ne peut plus modifier n'a pas d'avenir.

## Change Log

- 2026-12-09 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted` : motif de la 34-6 et de la 73-1a repris ; variante B (avis seul) écartée ; personnes de contact sans le défaut ; validation P1 à lancer (`99-1-validation-prompt-p1.md`).
