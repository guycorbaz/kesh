# Story 120-4a : factures fournisseurs et textes coupés en silence (lot de 6 bugs simples)

Status: in-progress

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API, ni calcul de TVA.*

*La story 120-4 prévue portait treize issues, au-delà de la borne de douze : elle est coupée en 120-4a (cette fiche) et 120-4b (écritures et avoirs).*

## Story

En tant qu'utilisateur qui saisit et suit ses factures fournisseurs,
je veux que l'écran montre l'état réel de la facture, le compte de chaque ligne et la vraie raison d'un refus,
afin de ne pas agir sur un état dépassé ni perdre une partie de mon texte sans le savoir.

## Comment lire cette fiche

- **Une section par issue.** § 1 et § 2 touchent la même fonction : dans cet ordre. Les autres sont indépendantes.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features` ; `D` = `R/supplier-invoices/[id]/+page.svelte`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #1018 | P3 | `D` |
| 2 | #1019 | P4 | `D`, quatre catalogues |
| 3 | #1649 | P3 | `D` |
| 4 | #1214 | P4 | `F/supplier-invoices/SupplierInvoiceForm.svelte`, `SupplierInvoiceLine.svelte` |
| 5 | #1765 | P4 | `F/supplier-invoices/SupplierInvoiceLine.svelte`, quatre catalogues |
| 6 | #1340 | P4 | cinq écrans, quatre catalogues |

**Modules touchés : cinq** (factures fournisseurs, clés d'API, articles, rappels, exercices). Les quatre derniers ne changent que d'un champ chacun, au § 6.

## § 1 — #1018 : une relecture lente écrase un geste plus récent

**Défaut.** `reloadAfterRefusal` (`D:817-845`) pose `invoice = await getSupplierInvoice(…)` sans regarder si un autre geste a répondu entre-temps. Une relecture partie avant ce geste remet à l'écran l'état d'avant.

**Voulu.** Une réponse dépassée ne change rien à l'écran.

**Correctif.**

- Un compteur `ordre`, simple variable `let` **non réactive**.
- Une fonction `poserFacture(f)` : `ordre++`, puis `invoice = f`. Elle remplace l'affectation directe aux **sept** gestes : payer (`:394`), annuler le règlement (`:465`), annuler (`:514`), valider (`:656`), repasser en brouillon (`:736`), joindre (`:863`), détacher (`:941`). Le chargement initial (`:337`) ne change pas.
- `reloadAfterRefusal` prend `const seq = ++ordre` **avant** l'appel et n'applique la réponse que si `seq === ordre`. Comparer les objets `invoice` ne suffirait pas : deux relectures croisées partent du même objet.
- Son résultat a trois valeurs au lieu d'un booléen : `'lue' | 'depassee' | 'echec'`.
  - `lue` : comportement actuel.
  - `depassee`, y compris si la relecture dépassée **échoue** : rien n'est écrit, ni `invoice`, ni `cycleOutcome`, ni l'effacement d'un refus ou de l'avis de doublon.
  - `echec` : comportement actuel.
- Appelants à adapter : `rereadAfterUnknownOutcome` (`:318`), `reloadAfterStaleRefusal` (`:568`), `confirmDelete` (`:801`), `attach` (`:866`, `:886`), `detach` (`:961`). **Piège** : `if (!(await reloadAfterRefusal()))` devient toujours faux avec une chaîne non vide, sans que le compilateur le signale. 
- **Après une issue inconnue, `rereadAfterUnknownOutcome` pose toujours l'encadré** (*Joindre* garde son message dans le sélecteur ; l'encadré part au geste suivant ou à une relecture réussie, comme aujourd'hui) : `rereadAfterUnknownOutcome` pose `verify` pour `lue` **et** pour `depassee`, `reread-failed` pour `echec` seulement, et rend `true` dans les trois cas. Dépassée, la relecture n'a rien écrit, mais l'écran montre un état plus récent encore : « vérifiez » reste juste. Sans cela, un paiement à la réponse perdue passerait sans un mot.

**Écarté.** Désactiver tous les boutons pendant la relecture : la page a sept gestes, et une relecture lente la bloquerait.

**Test rouge** (`supplier-unknown-outcome-page.test.ts`), promesses retenues :

1. *Payer* refusé « écran périmé », relecture retenue ; un second geste réussit ; la relecture rend l'ancien état. Attendu : l'état du second geste reste affiché, aucun encadré.
2. Deux relectures croisées, la plus ancienne arrive en dernier. Attendu : l'état de la plus récente.
3. Après un refus (non une issue inconnue), la relecture dépassée échoue. Attendu : aucun encadré « rechargez ».
4. Réponse de *Payer* perdue, relecture retenue ; *Détacher* réussit ; la relecture arrive, puis, en variante, échoue. Attendu : l'état de *Détacher*, et l'encadré `verify`.
5. Témoin : une relecture seule s'applique.

**Manuel** : rien, le comportement attendu est celui que l'on suppose.

## § 2 — #1019 : l'écran change d'état sans rien dire

**Défaut.** Quand la relecture après un refus change le statut, `clearBlockErrors` (`D:580-584`, appelée `:831`) efface le refus de *Payer*, d'*Annuler le règlement* ou d'*Annuler*. L'écran bascule sans un mot.

**Voulu.** Un avis dit que la facture a changé.

**Correctif.** Une valeur `'changed'` s'ajoute à `cycleOutcome` (`:288`) et à `unknownOutcomeText` (`:293`). L'encadré existant (`:1229-1236`) la rend.

- `reloadAfterRefusal` la pose à la place de `'known'` **seulement si** le statut a changé **et** qu'un des trois refus effacés était affiché. Lire les trois refus **avant** `clearBlockErrors`.
- `rereadAfterUnknownOutcome` pose ensuite son propre encadré (§ 1), qui l'emporte : il dit plus.
- `reloadAfterStaleRefusal` ne touche `cycleOutcome` que sur `'echec'`, comme aujourd'hui.
- *Payer*, *Annuler le règlement* et *Annuler* posent tous leur refus **avant** la relecture : `clearBlockErrors` l'efface donc bien. Garder cet ordre.

Clé neuve `supplier-invoices-changed-meanwhile` :

| Langue | Texte |
|---|---|
| fr | La facture a été modifiée entre-temps : voici son état actuel. |
| de | Die Rechnung wurde inzwischen geändert: Hier ist ihr aktueller Stand. |
| it | La fattura è stata modificata nel frattempo: ecco il suo stato attuale. |
| en | The invoice has been changed in the meantime: this is its current state. |

**Test rouge** (même fichier) : *Payer* refusé `409`, relecture au statut « payée » : encadré `data-outcome="changed"`, aucun refus. Même cas pour *Annuler le règlement* et *Annuler*. Témoins : même statut relu, le refus reste sous son bouton, sans encadré ; issue inconnue, `verify`.

**Manuel** : `factures-fournisseurs-et-paiements.tex`, paragraphe « Si la réponse se perd » (`:564-568`), ajouter : « Si quelqu'un d'autre a modifié la facture entre-temps, la fiche la relit et le dit. »

## § 3 — #1649 : la fiche ne montre pas le compte de charge

**Défaut.** Le tableau des lignes (`D:1317-1420`) n'a pas de colonne de compte, alors que la réponse porte `expenseAccountId` (`supplier-invoices.types.ts:209`). Pour le connaître, il faut ouvrir l'écriture.

**Correctif.**

- Une colonne après *Description*, en-tête `supplier-invoices-line-account-label` (« Compte de charge », clé existante dans les quatre langues).
- Cellule par `AccountLink`, sur le modèle de `R/credit-notes/[id]/+page.svelte:254-262` : `accountId`, libellé « numéro — nom », `at={{ date: invoice.invoiceDate }}`, `entryId` de l'écriture d'achat si la facture en porte une. Repli `#id` si le compte n'est pas trouvé.
- **Piège 1** : la page filtre `accounts` pour le règlement (`:365`). Garder une seconde liste **complète** pour les libellés, lue par `fetchAccounts(true)` (archivés compris) ; le menu du règlement se dérive de cette liste en écartant d'abord les comptes archivés, puis par le filtre actuel, inchangé. Un seul appel.
- **Piège 2** : `colspan={showVatColumn ? 5 : 4}` (ligne *Totaux*) devient `6 : 5`, et `colspan={8}` (TVA déductible) couvre la nouvelle largeur.
- Nom long : `max-w-[16rem] truncate`, avec `title`, comme la cellule du code TVA. À 1280 px, le tableau ne doit pas déborder.

**Test rouge** (`supplier-invoice-display-page.test.ts`) : une ligne au compte 6500 montre « 6500 — … » avec son lien ; un compte archivé garde son nom ; un compte inconnu montre `#id` ; un compte archivé n'est **pas** proposé au menu du règlement. Reprendre les attentes sur les colonnes de `supplier-invoice-vat-page.test.ts`.

**Manuel** : `factures-fournisseurs-et-paiements.tex`, à la description de la fiche : « Chaque ligne montre son compte de charge ; un clic ouvre le grand livre de ce compte. »

## § 4 — #1214 : corriger une ligne efface le refus d'une autre

**Défaut.** `SupplierInvoiceForm.svelte` garde tous les refus de montant dans `amountError` (`:641`). `onAmountInput` (`:1590`) et la saisie du montant attendu (`:1528`) l'effacent, quel que soit le champ fautif.

**Correctif.** Un second état, `amountErrorOwner` : `'expected'`, le `_uid` d'une ligne, ou `null`.

- Posé avec le refus : montant attendu (`:833`), prix de ligne (`:840`), ligne pas au centime (`:867`, dont `firstLineNotInCentimes` rend déjà l'indice), TVA facturée (`:877`). Relever de même tout autre `amountError =` du fichier.
- La saisie d'un champ n'efface que le refus dont elle est propriétaire. `onAmountInput` reçoit le `_uid` de la ligne ; `SupplierInvoiceLine` l'appelle au prix (`:209`), à la valeur déclarée (`:224`) et à la TVA facturée (`:333`).
- **La quantité** (`:190`) n'appelle rien aujourd'hui, alors qu'elle peut corriger une ligne qui n'est pas au centime : ajouter l'appel.
- `removeLine` (`:681`) efface tout refus de ligne : les numéros cités ne valent plus. Un refus `'expected'` reste.
- Une bascule HT/TTC n'efface aucun refus aujourd'hui ; cela ne change pas.

**Test rouge** (`SupplierInvoiceForm.test.ts`) : ligne 2 ambiguë, envoi, frappe au prix de la ligne 1 : le refus reste ; frappe au prix de la ligne 2 : il part. Même chose entre montant attendu et ligne. Quantité de la ligne fautive : il part. Suppression d'une ligne : il part.

**Manuel** : rien.

## § 5 — #1765 : « 0 % » pour dire « sans TVA »

**Défaut.** L'option sans TVA s'écrit `libelleTaux('0')` (`SupplierInvoiceLine.svelte:301`). Si la société a un taux exonéré à 0,00 %, la liste montre **deux options identiques, « 0 % »**.

**Décision du Project Lead** : acceptée.

**Correctif.** L'option de valeur `0` s'écrit « Sans TVA ». La valeur envoyée ne change pas. Les autres options non plus.

Clé neuve `supplier-invoices-line-vat-none` : fr « Sans TVA », de « Ohne MWST », it « Senza IVA », en « No VAT ».

**Comportement conservé, à connaître** : à la réouverture, un taux enregistré `0.00` se relit sur l'option « Sans TVA » (`alignVatRate`, `supplier-invoice-form.ts`). Kesh n'enregistre pas la différence entre les deux.

**Test rouge** : `SupplierInvoiceForm.test.ts:973` attend `['0 %', '8,1 %', '2,6 %']` ; il attend désormais « Sans TVA » en premier. Cas neuf : avec un taux 0,00 actif, les libellés sont tous distincts. Aucun E2E relevé ne choisit cette option par son texte (recherche de « 0 % » dans `frontend/tests/e2e`) ; à revérifier.

**Manuel** : `factures-fournisseurs-et-paiements.tex`, à la saisie d'une ligne : « Pour un achat sans TVA, choisissez *Sans TVA*. »

## § 6 — #1340 : cinq champs coupent un texte collé

**Défaut.** Un `maxlength` coupe en silence un texte collé trop long.

**Condition de l'issue** : retirer l'attribut seulement si le serveur refuse explicitement. **Vérifié champ par champ : les cinq bornes existent, en caractères.**

| Champ | Attribut | Refus du serveur | À l'écran |
|---|---|---|---|
| Nom d'une clé d'API | `R/settings/api-keys/+page.svelte:321` (255) | `api_keys.rs:133` | refus déjà écrit (`:169`), jamais atteint à cause de l'attribut |
| Description d'un article | `R/products/+page.svelte:957` (1000) | `products.rs:324` | à ajouter |
| Recherche des factures fournisseurs | `R/supplier-invoices/+page.svelte:351` (128) | `services/factures_fournisseur.rs:78` | à ajouter |
| Motif d'une suspension des rappels | `F/reminders/DunningPauseDialog.svelte:81` (500) | `dunning_reminders.rs:231` | à ajouter |
| Motif d'une réouverture d'exercice | `R/settings/fiscal-years/+page.svelte:950` (500) | `fiscal_years.rs:566` | message écrit (`:132`), mais **jamais montré** : il ne fait que désactiver le bouton |

**Correctif.** Retirer les cinq `maxlength`. Compter en caractères (`[...texte].length`), comme le serveur, sur le texte tel qu'il est envoyé.

- **Clé d'API** : rien d'autre.
- **Article** : une branche de `formValidation` (`:505`), à côté de celle du nom ; elle s'affiche au pied et bloque l'envoi. Ajouter le message à `nonPriceMessages()` (`:535`), pour que la saisie d'un prix ne l'efface pas. `formDescription` doit poser `formTouched` à la saisie, sinon le motif ne paraît pas.
- **Suspension** : au-delà de 500, message sous le champ et *Suspendre* désactivé.
- **Réouverture** : montrer `reopenClientError` sous le champ quand le motif n'est pas vide. Le motif vide reste muet, comme aujourd'hui.
- **Recherche** : au-delà de 128 caractères (texte rogné), message sous le champ, aucune recherche lancée et la recherche en attente annulée (`cancelPendingSearch`) ; la liste affichée reste. Sans ce contrôle, l'écran montrerait le message brut du serveur, « q : 128 caractères au plus ».

Clés neuves :

| Clé | fr | de | it | en |
|---|---|---|---|---|
| `product-error-description-too-long` | La description doit faire au plus 1000 caractères | Die Beschreibung darf höchstens 1000 Zeichen lang sein | La descrizione può avere al massimo 1000 caratteri | Description must be at most 1000 characters |
| `reminders-pause-note-too-long` | Le motif est trop long (500 caractères maximum). | Der Grund ist zu lang (max. 500 Zeichen). | Il motivo è troppo lungo (massimo 500 caratteri). | The reason is too long (500 characters maximum). |
| `supplier-invoices-search-too-long` | Recherche trop longue : 128 caractères au plus. | Suchbegriff zu lang: höchstens 128 Zeichen. | Ricerca troppo lunga: al massimo 128 caratteri. | Search too long: at most 128 characters. |

**Test rouge**, un cas par écran : aucun attribut `maxlength` (c'est lui qui porte le rouge : jsdom ne coupe pas une valeur posée par programme), puis un texte d'un caractère de trop montre le message, et l'appel au serveur ne part pas. Témoin : la borne exacte, avec un émoji, passe.

**Hors lot** : les `maxlength` des comptes bancaires relèvent de #1005 ; ceux de l'assistant de configuration et des réglages TVA ne sont pas dans l'issue.

**Manuel** :

- `carnet-d-adresses.tex:303` dit « un texte collé plus long est coupé », ce qui devient faux. Retirer cette phrase ; ajouter au tableau des refus de l'article (`:316-322`) : « une description de plus de 1000 caractères & la limite est fixe & raccourcissez la description ».
- `factures-fournisseurs-et-paiements.tex`, à la recherche de la liste : « La recherche compte 128 caractères au plus. »
- Clés d'API, exercices et suspension des rappels : les bornes y sont déjà (`gestion-de-votre-compte.tex:101`, `exercices-comptables.tex:213`, `facturation.tex:1417`). Rien à écrire.

## Critères d'acceptation

1. **AC-1 (#1018)** : une relecture dépassée par un geste ou par une autre relecture ne change ni la facture affichée, ni l'encadré, ni un refus. Après une issue inconnue, `rereadAfterUnknownOutcome` pose l'encadré, que la relecture soit lue, dépassée ou en échec (*Joindre* garde son message dans le sélecteur ; l'encadré part au geste suivant ou à une relecture réussie, comme aujourd'hui).
2. **AC-2 (#1019)** : après un refus de *Payer*, *Annuler le règlement* ou *Annuler*, une relecture qui change le statut affiche l'avis « modifiée entre-temps ». Une relecture au même statut garde le refus, sans avis.
3. **AC-3 (#1649)** : la fiche montre le compte de charge de chaque ligne, archivé compris, avec un lien vers son grand livre. Le menu du règlement propose les mêmes comptes qu'avant.
4. **AC-4 (#1214)** : un refus de montant ne part qu'à la saisie du champ ou de la ligne en cause, à la suppression d'une ligne ou à un nouvel envoi.
5. **AC-5 (#1765)** : l'option sans TVA s'appelle « Sans TVA » dans les quatre langues ; la valeur enregistrée est inchangée.
6. **AC-6 (#1340)** : aucun des cinq champs ne coupe le texte ; un texte trop long est refusé avec un message traduit, et la saisie reste.
7. **AC-7** : chaque issue a son commit et son test, vu rouge avant le correctif.
8. **AC-8** : les phrases de manuel ci-dessus sont écrites ; aucun PDF n'est commité.
9. **AC-9** : aucun fichier Rust, aucune migration, aucun changement d'API.

## Recoupements

- **Factures fournisseurs** : les epics de la TVA et l'Epic 41 (pièces) ont déjà modifié la fiche et le formulaire dans cette branche. Un travail encore ouvert d'un contributeur sur ces fichiers est à vérifier avant de commencer.
- **120-4b** : aucun fichier de production commun, hors catalogues et manuel.
- **`R/products/+page.svelte`** : l'Epic 80 (prix datés) le modifie ; l'ajout du § 6 se limite à une branche de `formValidation`.

## Tâches

- [x] T1 — § 1, puis § 2 (deux commits).
- [x] T2 — § 3, § 4, § 5 (un commit chacun).
- [x] T3 — § 6 (un commit).
- [ ] T4 — Catalogues : cinq clés neuves, quatre langues. Recompter `sitesTotal` de `i18n-keys.test.ts` **depuis la garde**, jamais à la main. `notice-inventory.test.ts` ne bouge pas : l'encadré du § 2 n'est pas un `Notice`.
- [ ] T5 — `i18n-libelle-en-dur.test.ts` : si le relevé bouge, nommer la déclaration avant de changer le nombre.
- [x] T6 — Manuel : phrases des § 2, 3, 5, 6. Relire les renvois avec `textes_coherents.rs`.
- [ ] T7 — Recette visuelle, sur données de démonstration : encadré du § 2 ; tableau des lignes à 1280 px, avec et sans colonne *Code TVA* ; liste des taux ; les cinq messages du § 6.
- [ ] T8 — Gate frontend, `cargo test -p kesh-i18n` et `textes_coherents` (les catalogues sont dans un crate), puis E2E complet au dernier commit de code.

## Notes de version (à reprendre au CHANGELOG)

- La fiche d'une facture fournisseur montre le compte de charge de chaque ligne (#1649).
- Quand une facture fournisseur a été modifiée par quelqu'un d'autre, la fiche le dit au lieu de changer d'état sans explication (#1019), et une réponse tardive n'efface plus un geste plus récent (#1018).
- À la saisie d'une facture fournisseur, le choix sans impôt s'appelle « Sans TVA » (#1765), et corriger une ligne n'efface plus le refus d'une autre (#1214).
- Un texte trop long n'est plus coupé en silence : nom d'une clé d'API, description d'un article, motif d'une suspension de rappels ou d'une réouverture d'exercice, recherche des factures fournisseurs (#1340).

## Angles morts assumés

- § 1 : le rang suit l'ordre de départ, non l'ordre d'écriture au serveur. Deux gestes en vol en même temps peuvent laisser l'écran sur l'état le plus ancien des deux ; sans double écriture, le serveur gardant chaque geste par le statut ou la version.
- § 1 : la garde protège la fiche ouverte. Deux onglets restent indépendants, comme aujourd'hui.
- § 2 : si seule la version change, sans le statut, le refus reste affiché et suffit.
- § 5 : « Sans TVA » et un taux exonéré à 0,00 % s'enregistrent de la même façon. Un code TVA distingue les cas pour une société inscrite.
- § 6 : une recherche trop longue, refusée sous le champ, est remplacée par le terme de l'adresse dès que l'on change de statut, de tri ou de page (`supplier-invoices/+page.svelte:119-123`).
- § 6 : une recherche trop longue écrite à la main dans l'adresse reçoit encore le message du serveur.

## Questions au Project Lead

Aucune.

## Dev Agent Record

### Agent Model Used

Claude Sonnet 5.6, mode « écrire d'abord ».

### Debug Log References

### Completion Notes List

- Code, tests, catalogues des quatre langues et manuel écrits ; **rien n'a été compilé, installé ni exécuté**. Aucun rouge ni vert n'a été vu. Pour chaque issue, un commit de test puis un commit de correctif.
- Restent : rouges et verts, mutations, `sitesTotal` et le relevé des libellés en dur (T4, T5), recette visuelle (T7), contrôles et E2E ciblés (T8 ; l'E2E complet vient après la revue).
- Écart : le test « second clic après une relecture en échec » (revue P2 de la 34-8, trois cas) attend désormais l'encadré `changed` au lieu d'aucun encadré, conséquence du § 2.
- Écart : § 4, `onAmountInput` garde sa signature ; le formulaire passe le `_uid` par la fermeture.

### File List

- `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte`, `supplier-unknown-outcome-page.test.ts`, `supplier-invoice-display-page.test.ts`
- `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`, `SupplierInvoiceLine.svelte`, `SupplierInvoiceForm.test.ts`
- `frontend/src/routes/(app)/supplier-invoices/+page.svelte`, `supplier-invoices-list-page.test.ts`
- `frontend/src/routes/(app)/products/+page.svelte`, `products-page.test.ts`
- `frontend/src/routes/(app)/settings/api-keys/+page.svelte`, `api-keys-page.test.ts`
- `frontend/src/routes/(app)/settings/fiscal-years/+page.svelte`, `fiscal-years-page.test.ts`
- `frontend/src/lib/features/reminders/DunningPauseDialog.svelte`, `DunningPauseDialog.test.ts` (neuf)
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, `carnet-d-adresses.tex`

## Change Log

| Date | Auteur | Changement |
|---|---|---|
| 2026-12-28 | Opus 5.6 | Rédaction, prémisses lues au code (`35b3704f0`). Six issues retenues : #1018, #1019, #1649, #1214, #1765, #1340. Aucune déjà corrigée, aucune sortie. Story 120-4 coupée en 120-4a et 120-4b. |
| 2026-12-28 | Opus 5.6 | Validation, passe 1 (complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW, tous remédiés après relecture au code : M1 (l'encadré d'une issue inconnue paraît même si la relecture est dépassée), L1 (bascule HT/TTC), L2 (phrase de manuel en doublon retirée), L3 (angle mort), L4 (`nonPriceMessages`), L5 (tests des catalogues). |
| 2026-12-28 | Sonnet 5.6 | Validation, passe 2 (ciblée sur `6b88171e9`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, reportés à l'étape 0 du développement : L1 (§ 1 et AC-1 bornés à `rereadAfterUnknownOutcome`), L2 (angle mort d'une relecture dépassée par une autre qui échoue). |
| 2026-12-28 | Sonnet 5.6 | Développement écrit : #1018, #1019, #1649, #1214, #1765, #1340, sans compilation ni exécution. Aucune issue sortie du lot. |
| 2026-12-28 | Sonnet 5.6 | Revue de code, passe 1 : 0/0/1 MEDIUM/3 LOW, tous remédiés, sans compilation. M1 remplace la règle du § 1 (compteur `ordre`) : rang au départ de chaque geste et relecture, une réponse n'est jetée que si une de rang supérieur est appliquée, un « rechargez » reste ; tests des séquences A et B. L1 (nom du compte à la ligne), L2 et L3 (manuel). `sitesTotal` 6694 recompté par lecture ; `listFiscalYears` simulé dans deux tests. |
