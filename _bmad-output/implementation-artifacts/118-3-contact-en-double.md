# Story 118-3 : un contact n'est plus recréé à l'aveugle après une réponse perdue (#1358)

Status: review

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
- **D2 — Le formulaire reste ouvert, saisie intacte.** C'est l'inverse de la 118-1 : la saisie est longue, et rien n'est parti chez un tiers. *(Décision du Project Lead du 2026-12-26.)*
- **D3 — Kesh relit les vingt derniers contacts créés**, actifs seulement, et cherche celui qui a **le même type et le même nom** que l'envoi. Une seule fonction, `chercherContactCree(type, nom, filtre)`, dans `features/contacts/`, sert aux deux écrans. Le nom comparé est celui qui a été **envoyé**, non celui du champ au retour. **Pour une personne, on compare le prénom et le nom** : le serveur recompose lui-même « Prénom Nom » (`contacts.rs`, `validate_common`), et le champ `name` que la page envoie n'est pas retenu. Le panneau ne demande que des fournisseurs (`isSupplier`).
- **D4 — Un avis, deux états**, au-dessus des boutons, composant `Notice` :
  - **non trouvé** : « a peut-être été créé », avec le bouton *Relire* ;
  - **trouvé** : l'avis nomme le contact et donne **sa date et son heure de création** (`createdAt`, par `formatSwissDateTime`, heure de Zurich). Dans un petit carnet, tout contact est parmi les vingt derniers : un homonyme ancien répond aussi. Le texte ne dit donc pas que c'est le bon ; il demande de voir. Pas de filtre sur la date : l'horloge du poste et celle du serveur peuvent différer, et l'écart cacherait un contact bien créé.
- **D4 bis — *Relire* figure dans les deux états.** Le serveur peut encore traiter la création quand la première relecture trouve un homonyme ancien. S'il y a plusieurs homonymes, l'avis montre le plus récent : le premier de la liste, triée par date de création décroissante.
- **D5 — Au panneau, un contact trouvé peut être retenu** : l'avis porte aussi *Retenir*, qui appelle une propriété neuve, `onRetained(contact)`. Le formulaire de la facture sélectionne le contact et ferme le panneau. Hors d'un état de saisie (`canWriteEntry` faux), il ferme le panneau, sans sélectionner ni toucher à la liste des fournisseurs ; cette branche est défensive, car le panneau est alors désactivé avec le reste du formulaire (`<fieldset disabled={frozen}>`). **Dans les deux cas, aucun message** : ceux d'`onSupplierCreated` disent « Fournisseur créé… », ce qui serait faux. Ses branches ne se reprennent donc pas. C'est le geste de l'utilisateur qui le désigne. Sans lui, il faudrait perdre la facture en cours (prémisse 9). Clé existante : `supplier-invoices-proposed-retain`.
- **D6 — *Créer* reste actif**, sans confirmation de plus. *(Même décision.)*
- **D7 — L'avis reste** jusqu'à une création réussie, la fermeture du formulaire ou l'ouverture d'un autre. Un refus certain ne l'efface pas : après un 409 « numéro IDE déjà pris », il explique le refus.
- **D8 — Première relecture automatique**, silencieuse si elle échoue : l'avis « non trouvé » invite alors à *Relire*. Un échec de *Relire*, lui, s'annonce par un toast : se taire laisserait croire que le contact n'existe pas.
- **D9 — Garde synchrone** : `if (formSubmitting) return;` et `if (saving) return;` en tête des deux fonctions.
- **D10 — La page relit aussi sa liste**, pour que le contact y paraisse.
- **D12 — Au panneau, *Annuler* est inactif pendant l'envoi** (`disabled={saving}`), comme *Créer*. Il est la seule sortie du panneau : une réponse perdue y est donc toujours annoncée.
- **D13 — Les deux textes neufs vont à l'espace `common-`**, partagé par les deux écrans. `lint-i18n-ownership` refuse au panneau toute clé hors de `supplier-invoices-` et des espaces globaux ; *Relire* (`invoice-settle-unknown-reread`) y demande une entrée à `KNOWN_VIOLATIONS`.
- **D11 — La modification d'un contact n'est pas concernée** : elle porte une version, et un second envoi est refusé (story 99-1).

**Écarts déclarés à la charte (ME4)** : l'avis porte deux phrases au lieu d'une, et au panneau deux actions (*Retenir*, *Relire*) quand un contact est trouvé ; le ton `erreur` est provisoire, comme à la 118-1 ; `attention` arrive avec la v0.30.0.

## Critères d'acceptation

1. **AC1 — page, issue inconnue.** Pour `TIMEOUT`, `NETWORK_ERROR`, 502, 504, 500 et une exception ordinaire : le formulaire reste ouvert, la saisie intacte ; l'avis (`data-testid="contact-create-unknown"`) paraît ; `createContact` n'a été appelée qu'une fois ; les vingt derniers contacts et la liste sont relus.
2. **AC2 — panneau, issue inconnue.** Mêmes cas, plus une réponse vide : même avis, `onCreated` n'est pas appelé, la facture en cours est intacte.
3. **AC3 — contact trouvé.** Même type et même nom parmi les vingt derniers : l'avis le nomme, avec sa date et son heure de création, qu'il soit récent ou ancien ; de plusieurs homonymes, il montre le plus récent. Au panneau, *Retenir* le sélectionne dans la facture et ferme le panneau, sans rien créer et sans aucun message ; hors saisie, il ferme seulement.
4. **AC4 — ce qui ne compte pas comme trouvé** : un nom différent, le même nom sous l'autre type, au panneau un contact qui n'est pas fournisseur.
5. **AC5 — *Relire*** relance la recherche, dans les deux états ; si le contact est apparu entre-temps, l'avis le montre, à la place de l'avis « non trouvé » ou d'un homonyme plus ancien. Son échec s'annonce et laisse l'avis.
6. **AC6 — jamais bloquer.** Avis affiché, *Créer* est actif et crée ; la réussite efface l'avis.
7. **AC7 — refus certain : rien ne change.** 400, 409 (IDE, numéro de client), 403 : messages d'aujourd'hui, aucun avis nouveau, aucune relecture.
8. **AC8 — modification** d'un contact : inchangée.
9. **AC9 — double envoi** dans le même instant : une seule requête, dans les deux écrans.
10. **AC10 — textes** : deux clés neuves dans les quatre catalogues, replis identiques au français.
11. **AC11 — manuel** : les règles y sont écrites.
12. **AC12 — rien au serveur** : aucun fichier `.rs` dans le `git diff`.
13. **AC13 — panneau, pendant l'envoi** : *Annuler* est inactif ; il redevient actif à la réponse, quelle qu'elle soit.

## Textes

**`common-contact-create-unknown`**

- **fr-CH** : `Kesh n’a pas confirmé la création : ce contact a peut-être été créé. Attendez une minute, puis cliquez sur « Relire » avant de le créer de nouveau.`
- **de-CH** : `Kesh hat die Erstellung nicht bestätigt: Dieser Kontakt wurde möglicherweise erstellt. Warten Sie eine Minute und klicken Sie dann auf «Neu lesen», bevor Sie ihn erneut erstellen.`
- **it-CH** : `Kesh non ha confermato la creazione: questo contatto potrebbe essere stato creato. Attendere un minuto, poi fare clic su «Rileggere» prima di crearlo di nuovo.`
- **en-CH** : `Kesh did not confirm the creation: this contact may have been created. Wait one minute, then click “Read again” before creating it again.`

**`common-contact-create-unknown-found`** (`{ $date }` : date et heure, `26.12.2026 14:05`)

- **fr-CH** : `Kesh n’a pas confirmé la création. Un contact « { $name } » est enregistré (créé le { $date }) : vérifiez s’il s’agit du vôtre avant d’en créer un autre.`
- **de-CH** : `Kesh hat die Erstellung nicht bestätigt. Ein Kontakt «{ $name }» ist erfasst (erstellt am { $date }): Prüfen Sie, ob es Ihrer ist, bevor Sie einen weiteren erstellen.`
- **it-CH** : `Kesh non ha confermato la creazione. Un contatto «{ $name }» è registrato (creato il { $date }): verificare se è il proprio prima di crearne un altro.`
- **en-CH** : `Kesh did not confirm the creation. A contact “{ $name }” is recorded (created on { $date }): check whether it is yours before creating another one.`

« N'a pas confirmé » reste vrai quand Kesh a répondu par une erreur 500 ou 503.

*Relire* reprend `invoice-settle-unknown-reread`.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche. Comparer avec l'Epic 72, qui touche la page.
- [x] **T1 — Tests rouges d'abord** (commit séparé) : `contacts-create-unknown-page.test.ts`, à côté de la page ; `SupplierCreatePanel.test.ts` et `SupplierInvoiceForm.test.ts`, complétés.
- [x] **T2 — `chercherContactCree`** dans un fichier neuf de `features/contacts/`, avec ses tests.
- [x] **T3 — Page.** Si `seq === editSeq` et que c'est une création (`!sent`) : l'avis. Sinon, le comportement d'aujourd'hui.
- [x] **T4 — Panneau.** Avis, *Relire*, *Retenir* (`onRetained`, et son traitement dans `SupplierInvoiceForm.svelte`), *Annuler* inactif (D12) ; l'entrée de `KNOWN_VIOLATIONS` (D13).
- [x] **T5 — Commentaires** : doc-comment d'`isSettlementOutcomeUnknown` (un emploi de plus, et pourquoi) ; en-tête du panneau.
- [x] **T6 — Catalogues**, `sitesTotal` recompté ; `notice-inventory.test.ts` : page 1 → 2, panneau 1 (neuf).
- [x] **T7 — E2E** (ci-dessous). **T8 — Manuel. T9 — Recette visuelle.**
- [ ] **T10 — Gates** (le ciblé est vert ; le complet et l'E2E complet restent à lancer par l'orchestrateur) : ciblé (`npm run check`, `lint-i18n-ownership`, vitest des contacts, des factures fournisseur et de `shared`), `textes_coherents` ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test | Critère | Mutation qui le rougit |
|---|---|---|
| Vitest page `<cas> : l'avis paraît, le formulaire reste` (six cas) | AC1 | M1 : branche retirée ; M2 : `isUnknownOutcome` à la place (500 et l'exception rougissent) |
| Vitest panneau `<cas> : l'avis paraît, rien n'est sélectionné` (six cas, et une réponse vide) | AC2 | M3 : branche retirée ; M4 : contrôle de la réponse vide retiré |
| Vitest `chercherContactCree` : nom, type, tri et filtre fournisseur | AC3, AC4 | M5 : type ignoré ; M6 : comparaison « commence par » ; M7 : tri par nom ; M8 : filtre fournisseur retiré |
| Vitest `chercherContactCree` : `deux homonymes, le plus récent est rendu` | AC3 | M22 : dernier homonyme de la liste rendu |
| Vitest `une personne se retrouve par son prénom et son nom` | AC3 | M16 : comparaison sur le `name` envoyé |
| Vitest `nom modifié après l'envoi : c'est le nom envoyé qui est cherché` | AC3 | M9 : nom lu dans le champ |
| Vitest panneau `Retenir sélectionne sans créer` | AC3 | M10 : *Retenir* appelle `create()` |
| Vitest `SupplierInvoiceForm` : `Retenir sélectionne, ferme le panneau et n'annonce rien` ; hors saisie, `Retenir ferme, ne sélectionne pas, laisse la liste et n'annonce rien` | AC3 | M20 : *Retenir* appelle `onCreated` (les deux cas rougissent) |
| Vitest `Relire, d'un homonyme ancien au contact neuf` (deux écrans) | AC5 | M21 : *Relire* absent de l'état « trouvé » |
| Vitest `un homonyme ancien : l'avis porte sa date de création` (contact de 2025, `createdAt` à 23 h 30 UTC) | AC3 | M17 : date retirée de l'avis ; M18 : date lue en UTC |
| Vitest panneau `Annuler est inactif pendant l'envoi, puis actif` | AC13 | M19 : `disabled` retiré |
| Vitest `Relire : apparition, puis échec annoncé` (deux écrans) | AC5 | M11 : échec silencieux |
| Vitest `Créer reste actif, la réussite efface l'avis` | AC6 | M12 : avis non effacé ; M13 : bouton grisé sous l'avis |
| Vitest `refus certain : aucun avis` | AC7 | M14 : toute erreur traitée en issue inconnue |
| Vitest `deux envois dans le même instant` (deux écrans) | AC9 | M15 : garde retirée, à chacun des deux sites |

Vingt-deux mutations.

| Test (Playwright) | Ce qu'il prouve |
|---|---|
| page : la requête va au serveur (`route.fetch()`), puis la réponse est coupée (`route.abort()`) | l'avis nomme le contact ; un seul contact au carnet |
| panneau : même coupure, puis *Retenir* | le fournisseur est sélectionné, un seul existe, les lignes de la facture sont intactes |

## Manuel

**1. `carnet-d-adresses.tex`**, à la suite de la note « Pendant que vous tapez… » (`:35-63`), une note neuve, premiers marqueurs `R` libres :

> **Si la réponse de Kesh n'arrive pas** pendant la création d'un contact (coupure du réseau, attente trop longue), ou si le serveur rend une erreur interne, Kesh ne sait pas si le contact est enregistré. Le formulaire reste ouvert, votre saisie aussi, et un avis le dit.

> Kesh cherche alors, parmi les vingt derniers contacts créés, un contact du même type et du même nom. S'il en trouve un, l'avis le nomme et donne la date et l'heure de sa création~; s'il y en a plusieurs, il nomme le plus récent. Un homonyme, même ancien, répond aussi~: cette date permet d'en juger. Si c'est le vôtre, cliquez sur \emph{Annuler}. Si ce n'est pas le vôtre, ou si Kesh n'en trouve aucun, attendez une minute, puis cliquez sur \emph{Relire}.

> Kesh n'empêche pas de créer le contact de nouveau. Seuls un numéro IDE ou un numéro de client déjà pris sont refusés.

**2. `factures-fournisseurs-et-paiements.tex`**, fin du paragraphe « Le fournisseur n'existe pas encore » (`:131-138`) :

> Si la réponse de Kesh n'arrive pas, un avis le dit, comme au carnet d'adresses (manuel, chapitre du carnet). Quand il nomme un fournisseur, vérifiez sa date de création~: \emph{Retenir} le sélectionne dans la facture, sans en créer un second. Pendant l'enregistrement, \emph{Annuler} est inactif.

Dans le même paragraphe, « Une erreur (numéro IDE déjà pris, par exemple) » est faux : le panneau n'envoie pas d'IDE (prémisse 3). Écrire « Une erreur (un pays que Kesh ne connaît pas, par exemple) » ; T0 le vérifie en saisissant un pays inventé.

Le renvoi emploie un `\label` posé sur la note neuve. Contrôle : PDF aplatis, « parmi les vingt derniers contacts créés ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-3/`), thème clair, base de démonstration jetable. Pour la page et pour le panneau : avis « non trouvé », avis « trouvé ». Panneau : après *Retenir*. Une capture en allemand, fenêtre étroite.

## Modules, version, notes de version

**Deux modules** : les contacts et les factures fournisseur. Release `c` pour cette story.

*Notes de version* : **Contacts et fournisseurs** : quand la réponse du serveur se perd pendant une création, Kesh le dit et montre le contact s'il est déjà enregistré. Auparavant, l'écran annonçait un échec, et un second clic créait un doublon.

## Angles morts assumés

- **Formulaire fermé, remplacé par un autre, ou page quittée pendant l'attente** : pas d'avis ni de recherche, mais un message qui nomme le contact et renvoie au carnet (revue P1).
- ***Relire* qui ne trouve toujours rien** : le bouton se grise le temps de la lecture, et l'avis reste le même. Aucun texte existant ne dit « toujours rien » sans prêter à confusion (« Aucun contact » se lirait « rien n'a été créé »).
- **Durée d'une relecture** : elle part une seule fois, sans rejeu ; un serveur muet la retient 30 secondes au plus.
- **Conflit de version et formulaire quitté** : le refus s'annonce toujours par le message du serveur. Seul reste muet, comme avant la story, le formulaire quitté pendant la relecture qui suit le 409 (Story 99-1).
- **Plus de vingt contacts créés entre-temps**, par un import ou l'API : la recherche peut manquer le contact. À la même seconde de création, l'ordre des vingt n'est pas fixé.
- **Réponse commencée puis figée** : le délai de 30 secondes ne couvre que l'attente de l'en-tête. Si le corps ne vient jamais, *Créer* et *Annuler* restent inactifs au panneau ; seul un rechargement en sort, et la saisie de la facture est perdue.
- **Un client de l'API** qui rejoue une création crée un second contact. Aucune clé d'idempotence ici.
- **Un contact déjà créé en double** ne se fusionne pas : on archive l'un des deux.

## Décision du Project Lead (2026-12-26)

- **Q1 — Garder le formulaire ouvert, avec *Créer* actif : oui.** Aucune question ouverte.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Validation, passe 1 (Fable 5.2, complète) : 0/0/1/7, remédiée en un lot (Opus 5.6). M1 : date et heure de création dans l'avis, texte neutre, manuel, test de l'homonyme ancien. LOW : clés sous `common-`, « n'a pas confirmé », exemple faux du manuel, écart ME4, tri sans départage, *Annuler* inactif, T3 réécrite. Q1 devient une décision. Mutations : 16 → 19. Passe ciblée à lancer.
- **2026-12-26** — Validation, passe 2 (Sonnet, ciblée, sur `4dd0f63f7..02eaebbf9`) : 0/0/1/2, remédiée en un lot (Opus 5.6). M1 : `onRetained`, sans message de création. LOW : *Relire* dans les deux états, réponse figée aux angles morts. Mutations : 19 → 21. Passe ciblée à lancer.
- **2026-12-26** — Validation, passe 3 (Haiku, ciblée, sur `02eaebbf9..409ba8ca4`) : 0/0/2/2, remédiée en un lot (Opus 5.6). M1 bis et L2 : *Retenir* n'annonce jamais rien et, hors saisie, ne touche pas à la liste. M2 : test des deux homonymes. L1 : AC5 reformulé. Mutations : 21 → 22. Passe ciblée (Sonnet) à lancer.
- **2026-12-26** — Validation, passe 4 (Sonnet, ciblée, sur `409ba8ca4..286bb538e`) : 0/0/0/3, corrigés en un lot, texte seul, contrôlés au `grep` (Opus 5.6) : « le plus récent » au manuel, branche défensive dite à D5, `SupplierInvoiceForm.test.ts` nommé à T1.
- **2026-12-26 — Validation terminée, `ready-for-dev`.** Quatre passes : 0/0/1/7 (Fable, complète), 0/0/1/2 (Sonnet), 0/0/2/2 (Haiku), 0/0/0/3 (Sonnet), les trois dernières ciblées. Aucun reclassement, aucun finding réfuté. 22 mutations, 13 critères.

### Dev Agent Record (2026-12-26, Opus 5.6)

**Étape 0.** Chaque prémisse a été relue à `4ba9012d5` : toutes tiennent. Lu notamment : `api-client.ts` (`request` : `catch { return undefined as T; }`), `crates/kesh-api/src/routes/contacts.rs:794-805` (création, puis `count_issued_by_contact(…).await?`) et `:432` (`format!("{f} {l}")`), `SupplierCreatePanel.svelte:119-148`, la page `:643-764`. L'Epic 72 ne touche plus la page : son diff (72-6a) est déjà dans `main`. Le pays inconnu, exemple neuf du manuel, est bien refusé au panneau (`v0174-correctifs.spec.ts`, #817, rejoué).

**Ce que la fiche ne disait pas : D12 ferme un chemin que deux tests gardaient.** Le relevé C2 de la 48-12b (créer le fournisseur, *Annuler* pendant l'envoi, enregistrer la facture, puis « Fournisseur créé, non sélectionné. ») n'est plus atteignable à l'écran. `supplier-invoice-duplicate.spec.ts` cliquait *Annuler* pendant l'envoi : ce passage vérifie maintenant qu'*Annuler* est inactif, puis que le fournisseur est sélectionné à la réponse. Le test Vitest jumeau reste, retitré « défense en profondeur ». La branche d'`onSupplierCreated` et sa clé de message restent ; leur commentaire le dit.

**Fait.** T1 à T9. `chercherContactCree` et l'état de l'avis (`CreationInconnue` : signaler, relire, effacer) vivent dans `features/contacts/creation-inconnue.svelte.ts`.

**Écarts à la fiche.**

1. **L'état de l'avis est partagé** par les deux écrans, dans une classe, au lieu d'être écrit deux fois (règle DRY). Elle entre dans la liste close `CLASSES_ADMISES` d'`i18n-libelle-en-dur.test.ts`, avec sa justification.
2. **`chercherContactCree(type, nom, filtre)`** : `nom` est un objet (`name`, `firstName`, `lastName`), pour comparer séparément le prénom et le nom d'une personne.
3. ***Retenir* est inactif pendant un nouvel envoi**, comme *Annuler* : c'est l'autre sortie du panneau, et D12 suppose qu'il n'y en a pas pendant l'envoi.
4. ***Relire*, sur la page, relit aussi la liste** (D10 ne le disait que de la première relecture). Il est inactif pendant une relecture, comme à la 118-1.
5. **Fermer le formulaire fait taire une relecture en cours** : aucun toast d'échec pour un avis qui n'est plus là.
6. **Fenêtre étroite** : la mise en page de Kesh garde une largeur minimale de 1280 px ; à 420 px, l'écran défile et l'avis ne se resserre pas (même constat qu'à la 118-1).

**Mutations.** Les vingt-deux de la fiche, jouées une à une, celles qui ont un site par écran à chacun des deux : 32 jouées, 32 rouges, aucune survivante. M11 et M16 vivent dans le module partagé. Après chacune, fichier restauré et `git diff` vide.

**Ce qui a tourné.** Rouge, avant le code : 35 tests rouges, et le fichier de `chercherContactCree` en échec d'import. Vert : Vitest ciblé (contacts, factures fournisseur, `lib/shared`, `components/ui`), 2255 tests dans 137 fichiers ; `npm run check`, 0 erreur ; `lint-i18n-ownership` ; `npm run build` ; `textes_coherents` 81/81. La suite Vitest entière : 11079 tests verts dans 615 fichiers, au code du dernier commit de développement (un premier passage avait 10 rouges dans trois fichiers de test : décompte `sitesTotal`, liste des classes, montage du test neuf ; corrigés).

**E2E de la story**, base et port propres : sept specs (`contact-create-unknown-outcome`, `supplier-invoice-duplicate`, `contacts`, `contact-form-layout`, `contact-duplicate-probe`, `supplier-documents`, `v0174-correctifs`), 46 verts, 2 sautés (déjà sautés avant la story). Le serveur est un binaire déjà compilé du même code Rust (aucun `.rs` ne change), avec les catalogues de la branche.

**Ce qui n'a pas tourné.** Ni le gate complet, ni l'E2E complet. Les PDF des manuels ne sont pas régénérés dans la branche ; le manuel utilisateur a été compilé hors du dépôt, les deux passages et le renvoi s'y lisent.

**Captures** (hors du dépôt, `kesh-gate-logs/s118-3/`, page `avant-apres.html`) : avant (carnet, panneau) ; non trouvé et trouvé, aux deux écrans ; après *Retenir* ; allemand, fenêtre étroite, aux deux écrans. Regardées une à une.

**Fichiers.** Neufs : `frontend/src/lib/features/contacts/creation-inconnue.svelte.ts` et `.test.ts`, `contacts-create-unknown-page.test.ts`, `frontend/tests/e2e/contact-create-unknown-outcome.spec.ts`. Modifiés : la page des contacts, `SupplierCreatePanel.svelte` et `.test.ts`, `SupplierInvoiceForm.svelte` et `.test.ts`, `unknown-outcome.ts` (commentaire), `lint-i18n-ownership.js`, `notice-inventory.test.ts`, `i18n-keys.test.ts` (`sitesTotal` 5838 → 5845), `i18n-libelle-en-dur.test.ts`, `supplier-invoice-duplicate.spec.ts`, les quatre `messages.ftl`, `carnet-d-adresses.tex` (R2019 à R2021), `factures-fournisseurs-et-paiements.tex` (R2022).

- **2026-12-26 — Développement terminé, `review`** (Opus 5.6). Gate ciblé vert ; gate complet et E2E complet à lancer.

- **2026-12-26 — Revue de code P1** (Sonnet 5.6, complète) : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 4 LOW. **Remédiation** (Opus 5.6) :
  - **M1**, prémisse lue au code : `openCreate` et `openEdit` posent `formOpen = true` sur `true`, l'effet ne repart pas. Une seule fonction, `changerDeFormulaire`, est appelée par l'effet, par les deux ouvertures et au départ de la page. La réussite d'une création en vol ne ferme plus le formulaire ouvert depuis : défaut antérieur à la story, corrigé du même geste.
  - **Message hors formulaire** : clé neuve `common-contact-create-unknown-elsewhere`, quatre langues. Les textes existants ne convenaient pas : l'un renvoie à *Relire*, absent de l'écran, l'autre suppose le contact trouvé, et les messages du client HTTP invitent à réessayer. Message durable (`notifyError`), `sitesTotal` 5845 → 5846.
  - **Panneau du fournisseur** : pas de second formulaire possible (recréé à chaque ouverture, *Annuler* inactif pendant l'envoi). Restait la page quittée pendant l'envoi, muette : même message.
  - **L1** : trois règles au manuel (archivés, fournisseurs seulement, durée de l'avis), et le message hors formulaire. **L2** : `listContacts` accepte `CallOptions` ; la relecture part avec `retry: false`. *Relire* sans résultat : angle mort. **L3** : jeton périmé au départ de la page. **L4** : deux tests du jeton.
  - **Contrôles** : tests rouges d'abord (10 rouges) ; `test:unit` entier 11090 verts, 615 fichiers ; `check`, `lint-i18n-ownership` verts ; `textes_coherents` 81/81 ; les sept specs E2E, 47 verts, 2 sautés (un test neuf : l'avis ne suit pas sur la fiche d'un autre contact) ; 21 mutations (14 du correctif, 7 rejouées de la fiche), 21 rouges, code restauré. Gate complet et E2E complet non lancés. Pas de capture neuve : aucun état visible n'est ajouté, sauf un message durable du modèle existant.

- **2026-12-26 — Revue de code P2** (Opus 5.6, complète) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 4 LOW. **Remédiation en un lot** (Opus 5.6) :
  - **L1** : l'exception du conflit de version est retirée du `catch` de `submitForm`. Tout refus d'un envoi dont le formulaire a changé s'annonce. `resolveEditConflict` ne perd aucun cas : il rendait déjà la main, sans rien dire, dès que le jeton était périmé.
  - **L2** : le message hors formulaire dit d'attendre une minute, dans les quatre langues, au repli et au manuel.
  - **L3** : `changerDeFormulaire` appelle `resetProbes`, dont il est le seul appelant ; l'effet et le nettoyage devenus doubles sont retirés.
  - **L4** : la phrase du formulaire quitté passe de R2019 à R2021, où elle dit que Kesh ne cherche pas ; D7 complétée.
  - **Contrôles** : tests d'abord (8 rouges) ; `test:unit` entier 11094 verts, 615 fichiers ; `check`, `lint-i18n-ownership` verts ; `textes_coherents` 81/81 ; les sept specs E2E, 47 verts, 2 sautés ; 9 mutations, 9 rouges, code restauré ; manuel utilisateur compilé hors du dépôt. Gate complet et E2E complet non lancés.
- **2026-12-26** — Revue de code, passe 3 (Sonnet 5.6, ciblée, sur `3a8865ec4`) : 0/0/0/1. Le commentaire disait qu'un clic hors du cadre ferme le formulaire ; `PagePanel` ne se ferme que sur Échap. Corrigé aux deux endroits, contrôlé par `grep`, sans passe de plus. Tendance : passe 1 (Sonnet) 0/0/1/4, passe 2 (Opus) 0/0/0/4, passe 3 (Sonnet) 0/0/0/1. **Revue terminée** ; gate complet et E2E complet à passer.
- **2026-12-27** — Réunie à la branche des 118-7 et 118-8 (`65435c316`) ; revue de la fusion (Opus 5.6) : fidèle, aucun finding sur cette story. **Revue terminée** ; gate complet en file sur la tête poussée.
