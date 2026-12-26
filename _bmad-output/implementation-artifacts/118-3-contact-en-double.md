# Story 118-3 : un contact n'est plus recréé à l'aveugle après une réponse perdue (#1358)

Status: drafted

*Epic 118, story 118-3 ; issue [#1358](https://github.com/guycorbaz/kesh/issues/1358) (`bug`, **P2**, v0.31.0). **Sans migration, sans changement de l'API, sans code serveur.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Tout est établi par lecture ; rien n'a été rejoué.*

## Story

En tant que Comptable qui crée un contact ou un fournisseur,
je veux que Kesh me dise quand il ne sait pas si le contact est enregistré, et qu'il me montre celui qui l'est déjà,
afin de ne pas le créer deux fois.

**La règle : signaler, jamais bloquer.** Kesh ne fusionne rien, ne choisit rien et n'interdit pas de recréer.

## Prémisses vérifiées au code

Abréviations : **page** = `frontend/src/routes/(app)/contacts/+page.svelte` ; **panneau** = `frontend/src/lib/features/supplier-invoices/SupplierCreatePanel.svelte`.

1. **Deux appelants de `createContact`, pas un de plus** : la page (`submitForm`, `:643-764`) et le panneau « Nouveau fournisseur » de la facture fournisseur (`create`, `:119-148`).
2. **Le défaut est réel dans les deux.** `TIMEOUT` et `NETWORK_ERROR` tombent dans le cas général : le message de l'erreur s'affiche, le formulaire reste ouvert, le bouton redevient actif. Un second clic crée un second contact.
3. **Un contact qui porte un numéro IDE ou un numéro de client est déjà protégé** : la base les veut uniques par société (`uq_contacts_company_ide`, `uq_contacts_company_client_number`), et le second envoi est refusé en 409. L'issue ne le dit pas. **Le défaut vise donc les contacts sans IDE ni numéro de client.** C'est toujours le cas du panneau, qui n'envoie ni l'un ni l'autre.
4. **Un 500 peut suivre une création réussie.** La route enregistre le contact, puis compte ses factures avant de répondre (`crates/kesh-api/src/routes/contacts.rs:792-805`). Si ce compte échoue, le contact existe et l'écran annonce une erreur. La règle étroite d'`isUnknownOutcome` ne suffit donc pas ici (D1).
5. **Une réponse coupée après l'en-tête rend `undefined`**, sans erreur (`api-client.ts`, fin de `request`). La page n'en souffre pas : le 201 prouve la création. **Le panneau transmet `undefined` au parent** (`onCreated(created)`), qui lit `contact.id`.
6. **Les avertissements de nom proche ne suffisent pas à vérifier.** Ils ne se relancent pas après l'échec. Ils se taisent si le nom n'a aucun mot de trois lettres, et ne lisent que vingt contacts par ordre alphabétique (`duplicate-probe.ts`, limites écrites au manuel).
7. **La liste sait trier par date de création** (`sortBy=CreatedAt`, `sortDirection=Desc`, page `:86` et `contacts.rs`). Les derniers contacts créés se lisent donc en une requête existante.
8. **Aucune garde contre deux envois simultanés** dans `submitForm` ni dans `create` : seul le bouton grisé les empêche. `onPanelKeydown` du panneau, lui, contrôle `saving`.
9. **Après *Annuler*, le panneau ne laisse aucun recours** : la liste des fournisseurs de la facture n'est pas relue. Un fournisseur créé dont la réponse s'est perdue n'y paraît pas avant un rechargement, qui perd la saisie de la facture.

## Décisions de conception

- **D1 — Le prédicat est `isSettlementOutcomeUnknown`**, la règle large : réponse perdue, tout 5xx, toute exception qui n'est pas une `ApiError`. Raison : prémisse 4. Au panneau, une réponse vide compte aussi (prémisse 5). Un 4xx reste un refus certain, inchangé.
- **D2 — Le formulaire reste ouvert, saisie intacte.** C'est l'inverse de la 118-1 : la saisie est longue, et rien n'est parti chez un tiers. Voir Q1.
- **D3 — Kesh relit les vingt derniers contacts créés**, actifs seulement, et cherche celui qui a **le même type et le même nom** que l'envoi. Une seule fonction, `chercherContactCree(type, nom, filtre)`, dans `features/contacts/`, sert aux deux écrans. Le nom comparé est celui qui a été **envoyé**, non celui du champ au retour. **Pour une personne, on compare le prénom et le nom** : le serveur recompose lui-même « Prénom Nom » (`contacts.rs`, `validate_common`), et le champ `name` que la page envoie n'est pas retenu. Le panneau ne demande que des fournisseurs (`isSupplier`).
- **D4 — Un avis, deux états**, au-dessus des boutons, composant `Notice` :
  - **non trouvé** : « a peut-être été créé », avec le bouton *Relire* ;
  - **trouvé** : l'avis nomme le contact. Un homonyme plus ancien peut répondre à la recherche ; le texte dit donc « sans doute » et demande de vérifier.
- **D5 — Au panneau, un contact trouvé peut être retenu** : l'avis porte alors *Retenir*, qui appelle `onCreated(contact)`, comme après une création. C'est le geste de l'utilisateur qui le désigne. Sans lui, il faudrait perdre la facture en cours (prémisse 9). Clé existante : `supplier-invoices-proposed-retain`.
- **D6 — *Créer* reste actif**, sans confirmation de plus.
- **D7 — L'avis reste** jusqu'à une création réussie ou la fermeture du formulaire. Un refus certain ne l'efface pas : après un 409 « numéro IDE déjà pris », il explique le refus.
- **D8 — Première relecture automatique**, silencieuse si elle échoue : l'avis « non trouvé » invite alors à *Relire*. Un échec de *Relire*, lui, s'annonce par un toast : se taire laisserait croire que le contact n'existe pas.
- **D9 — Garde synchrone** : `if (formSubmitting) return;` et `if (saving) return;` en tête des deux fonctions.
- **D10 — La page relit aussi sa liste**, pour que le contact y paraisse.
- **D11 — La modification d'un contact n'est pas concernée** : elle porte une version, et un second envoi est refusé (story 99-1).

**Écart déclaré à la charte** : le ton `erreur` est provisoire, comme à la 118-1 ; `attention` arrive avec la v0.30.0.

## Critères d'acceptation

1. **AC1 — page, issue inconnue.** Pour `TIMEOUT`, `NETWORK_ERROR`, 502, 504, 500 et une exception ordinaire : le formulaire reste ouvert, la saisie intacte ; l'avis `contact-create-unknown` paraît ; `createContact` n'a été appelée qu'une fois ; les vingt derniers contacts et la liste sont relus.
2. **AC2 — panneau, issue inconnue.** Mêmes cas, plus une réponse vide : même avis, `onCreated` n'est pas appelé, la facture en cours est intacte.
3. **AC3 — contact trouvé.** Même type et même nom parmi les vingt derniers : l'avis le nomme. Au panneau, *Retenir* le sélectionne dans la facture, sans rien créer.
4. **AC4 — ce qui ne compte pas comme trouvé** : un nom différent, le même nom sous l'autre type, au panneau un contact qui n'est pas fournisseur.
5. **AC5 — *Relire*** relance la recherche ; l'avis passe à « trouvé » si le contact est apparu. Son échec s'annonce et laisse l'avis.
6. **AC6 — jamais bloquer.** Avis affiché, *Créer* est actif et crée ; la réussite efface l'avis.
7. **AC7 — refus certain : rien ne change.** 400, 409 (IDE, numéro de client), 403 : messages d'aujourd'hui, aucun avis nouveau, aucune relecture.
8. **AC8 — modification** d'un contact : inchangée.
9. **AC9 — double envoi** dans le même instant : une seule requête, dans les deux écrans.
10. **AC10 — textes** : deux clés neuves dans les quatre catalogues, replis identiques au français.
11. **AC11 — manuel** : les règles y sont écrites.
12. **AC12 — rien au serveur** : aucun fichier `.rs` dans le `git diff`.

## Textes

**`contact-create-unknown`**

- **fr-CH** : `Kesh n’a pas répondu : ce contact a peut-être été créé. Attendez une minute, puis cliquez sur « Relire » avant de le créer de nouveau.`
- **de-CH** : `Kesh hat nicht geantwortet: Dieser Kontakt wurde möglicherweise erstellt. Warten Sie eine Minute und klicken Sie dann auf «Neu lesen», bevor Sie ihn erneut erstellen.`
- **it-CH** : `Kesh non ha risposto: questo contatto potrebbe essere stato creato. Attendere un minuto, poi fare clic su «Rileggere» prima di crearlo di nuovo.`
- **en-CH** : `Kesh did not answer: this contact may have been created. Wait one minute, then click “Read again” before creating it again.`

**`contact-create-unknown-found`**

- **fr-CH** : `Kesh n’a pas répondu, mais « { $name } » figure parmi les derniers contacts créés. C’est sans doute celui-ci : vérifiez avant de le créer de nouveau.`
- **de-CH** : `Kesh hat nicht geantwortet, aber «{ $name }» ist unter den zuletzt erstellten Kontakten. Es ist wahrscheinlich dieser: Prüfen Sie dies, bevor Sie ihn erneut erstellen.`
- **it-CH** : `Kesh non ha risposto, ma «{ $name }» figura tra gli ultimi contatti creati. È probabilmente questo: verificare prima di crearlo di nuovo.`
- **en-CH** : `Kesh did not answer, but “{ $name }” is among the latest contacts created. It is probably this one: check before creating it again.`

*Relire* reprend `invoice-settle-unknown-reread`.

## Tâches

- [ ] **T0** — Relire les lignes citées à la tête de la branche. Comparer avec l'Epic 72, qui touche la page.
- [ ] **T1 — Tests rouges d'abord** (commit séparé) : `contacts-create-unknown-page.test.ts`, à côté de la page ; `SupplierCreatePanel.test.ts`, complété.
- [ ] **T2 — `chercherContactCree`** dans un fichier neuf de `features/contacts/`, avec ses tests.
- [ ] **T3 — Page.** La branche passe **avant** la garde « formulaire fermé pendant l'attente » seulement si le formulaire est encore ouvert ; sinon le toast d'aujourd'hui reste, et la liste se relit.
- [ ] **T4 — Panneau.** Avis, *Relire*, *Retenir*.
- [ ] **T5 — Commentaires** : doc-comment d'`isSettlementOutcomeUnknown` (un emploi de plus, et pourquoi) ; en-tête du panneau.
- [ ] **T6 — Catalogues**, `sitesTotal` recompté ; `notice-inventory.test.ts` : page 1 → 2, panneau 1 (neuf).
- [ ] **T7 — E2E** (ci-dessous). **T8 — Manuel. T9 — Recette visuelle.**
- [ ] **T10 — Gates** : ciblé (`npm run check`, `lint-i18n-ownership`, vitest des contacts, des factures fournisseur et de `shared`), `textes_coherents` ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test | Critère | Mutation qui le rougit |
|---|---|---|
| Vitest page `<cas> : l'avis paraît, le formulaire reste` (six cas) | AC1 | M1 : branche retirée ; M2 : `isUnknownOutcome` à la place (500 et l'exception rougissent) |
| Vitest panneau `<cas> : l'avis paraît, rien n'est sélectionné` (six cas, et une réponse vide) | AC2 | M3 : branche retirée ; M4 : contrôle de la réponse vide retiré |
| Vitest `chercherContactCree` : nom, type, tri et filtre fournisseur | AC3, AC4 | M5 : type ignoré ; M6 : comparaison « commence par » ; M7 : tri par nom ; M8 : filtre fournisseur retiré |
| Vitest `une personne se retrouve par son prénom et son nom` | AC3 | M16 : comparaison sur le `name` envoyé |
| Vitest `nom modifié après l'envoi : c'est le nom envoyé qui est cherché` | AC3 | M9 : nom lu dans le champ |
| Vitest panneau `Retenir sélectionne sans créer` | AC3 | M10 : *Retenir* appelle `create()` |
| Vitest `Relire : apparition, puis échec annoncé` (deux écrans) | AC5 | M11 : échec silencieux |
| Vitest `Créer reste actif, la réussite efface l'avis` | AC6 | M12 : avis non effacé ; M13 : bouton grisé sous l'avis |
| Vitest `refus certain : aucun avis` | AC7 | M14 : toute erreur traitée en issue inconnue |
| Vitest `deux envois dans le même instant` (deux écrans) | AC9 | M15 : garde retirée, à chacun des deux sites |

Seize mutations.

| Test (Playwright) | Ce qu'il prouve |
|---|---|
| page : la requête va au serveur (`route.fetch()`), puis la réponse est coupée (`route.abort()`) | l'avis nomme le contact ; un seul contact au carnet |
| panneau : même coupure, puis *Retenir* | le fournisseur est sélectionné, un seul existe, les lignes de la facture sont intactes |

## Manuel

**1. `carnet-d-adresses.tex`**, à la suite de la note « Pendant que vous tapez… » (`:35-63`), une note neuve, premiers marqueurs `R` libres :

> **Si la réponse de Kesh n'arrive pas** pendant la création d'un contact (coupure du réseau, attente trop longue, erreur du serveur), Kesh ne sait pas si le contact est enregistré. Le formulaire reste ouvert, votre saisie aussi, et un avis le dit.

> Kesh cherche alors, parmi les vingt derniers contacts créés, un contact du même type et du même nom. S'il en trouve un, l'avis le nomme~: c'est sans doute le vôtre, mais un homonyme récent répond aussi. Vérifiez, puis cliquez sur \emph{Annuler}. Sinon, attendez une minute, puis cliquez sur \emph{Relire}.

> Kesh n'empêche pas de créer le contact de nouveau. Seuls un numéro IDE ou un numéro de client déjà pris sont refusés.

**2. `factures-fournisseurs-et-paiements.tex`**, fin du paragraphe « Le fournisseur n'existe pas encore » (`:131-138`) :

> Si la réponse de Kesh n'arrive pas, un avis le dit, comme au carnet d'adresses (manuel, chapitre du carnet). Quand il nomme le fournisseur déjà créé, \emph{Retenir} le sélectionne dans la facture, sans en créer un second.

Le renvoi emploie un `\label` posé sur la note neuve. Contrôle : PDF aplatis, « parmi les vingt derniers contacts créés ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-3/`), thème clair, base de démonstration jetable. Pour la page et pour le panneau : avis « non trouvé », avis « trouvé ». Panneau : après *Retenir*. Une capture en allemand, fenêtre étroite.

## Modules, version, notes de version

**Deux modules** : les contacts et les factures fournisseur. Release `c` pour cette story.

*Notes de version* : **Contacts et fournisseurs** : quand la réponse du serveur se perd pendant une création, Kesh le dit et montre le contact s'il est déjà enregistré. Auparavant, l'écran annonçait un échec, et un second clic créait un doublon.

## Angles morts assumés

- **Formulaire fermé pendant l'attente** : pas d'avis. À la page, le toast d'erreur d'aujourd'hui paraît et la liste se relit. Au panneau, rien ne le dit.
- **Plus de vingt contacts créés entre-temps**, par un import ou l'API : la recherche peut manquer le contact.
- **Un client de l'API** qui rejoue une création crée un second contact. Aucune clé d'idempotence ici.
- **Un contact déjà créé en double** ne se fusionne pas : on archive l'un des deux.

## Question ouverte au Project Lead

- **Q1 — Garder le formulaire ouvert, avec *Créer* actif ?** *Recommandation* : **oui.** La saisie d'un contact est longue, et un doublon se répare. À la 118-1, la fenêtre se ferme parce qu'un second e-mail ne se rattrape pas. L'autre voie, fermer et relire la liste, est plus sûre contre un clic de trop, mais perd la saisie quand rien n'a été enregistré.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
