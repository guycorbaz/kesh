# Story 120-4b : écritures, plan comptable et avoirs (lot de 7 bugs simples)

Status: review

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Aucune migration, aucun changement d'API, aucun calcul de TVA. Un seul fichier Rust de production (§ 6).*

*Seconde moitié de la story 120-4 prévue ; la première est la 120-4a (factures fournisseurs).*

## Story

En tant qu'utilisateur qui saisit des écritures et émet des avoirs,
je veux des textes dans ma langue, des fenêtres qui se comportent comme les autres et des montants exacts,
afin de comprendre ce que Kesh me dit et d'envoyer au client un avoir dans sa langue.

## Comment lire cette fiche

- **Une section par issue.** § 1 et § 2 touchent la même page : dans cet ordre. Les autres sont indépendantes.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features` ; `J` = `R/journal-entries/[id]/+page.svelte`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2224, #2231 | P4 | `J`, quatre catalogues |
| 2 | #1848 | P3 | `J` |
| 3 | #2134 | P3 | `R/journal-entries/+page.svelte`, `R/accounts/+page.svelte`, quatre catalogues |
| 4 | #1213 | P4 | `F/journal-entries/balance.ts`, `vat-lines.ts`, quatre catalogues ; replis de texte seulement : `JournalEntryForm.svelte`, `VatAssistant.svelte`, `fx-refusals.ts`, `InvoiceForm.svelte` |
| 5 | #2227 | P3 | `R/credit-notes/[id]/+page.svelte` |
| 6 | #859 (avoir) | P3 | `crates/kesh-api/src/routes/credit_notes.rs` |

**Modules touchés : cinq** (écritures, plan comptable, avoirs, factures pour un repli de texte au § 4, `kesh-api`), à la borne : rien ne s'y ajoute. L'éclatement bancaire, le prix unitaire d'une facture client et le montant en devise des soldes de départ changent de comportement (§ 4) sans que leur code change.

## § 1 — #2224 et #2231 : textes français en dur à la fiche d'une écriture

**Défaut.** Six textes de `J` restent en français dans les trois autres langues : `:336` « Identifiant d'écriture invalide », `:358` « Erreur de chargement de l'écriture », `:725` (titre de l'onglet), `:862` et `:883` « Écriture n°… », `:1112` « Total ».

**Correctif.** Chacun passe par `i18nMsg`, déjà importé. **Piège** : `journal-entries-col-total` vaut « Betrag » en allemand ; il ne convient pas à la ligne des sommes. Clés neuves :

| Clé | fr | de | it | en |
|---|---|---|---|---|
| `journal-entry-detail-total-row` | Total | Total | Totale | Total |
| `journal-entry-detail-title` | Écriture n° { $number } | Buchung Nr. { $number } | Scrittura n. { $number } | Entry No. { $number } |
| `journal-entry-detail-title-unknown` | Écriture | Buchung | Scrittura | Entry |
| `journal-entry-detail-invalid-id` | Identifiant d'écriture invalide | Ungültige Buchungskennung | Identificativo della scrittura non valido | Invalid entry identifier |
| `journal-entry-detail-load-error` | Erreur de chargement de l'écriture | Fehler beim Laden der Buchung | Errore nel caricamento della scrittura | Error loading the entry |

- `number` se passe en **texte** (`String(entry.entryNumber)`) : Fluent formaterait un nombre avec un séparateur de milliers.
- Le français gagne une espace après « n° », comme les autres textes. Deux E2E cherchent « Écriture n° » par début de texte (`journal-entry-unknown-outcome.spec.ts:154`, `fx-entries.spec.ts:668`), et `supplier-documents.spec.ts:435` par motif : ils tiennent. En revanche, `journal-entry-page.test.ts` cherche le numéro collé, comme « Écriture n°12 » (`:207`, `:545`, `:599`, `:729`, `:885`, `:1044`, `:1064`, `:1472`) : à adapter. Un `grep` de « n° » suivi d'un chiffre le confirme.
- Le suffixe « — Kesh » de l'onglet ne change pas (`titres-d-onglet.test.ts`).

Les deux issues partagent les mêmes lignes : deux commits, #2224 (« Total ») puis #2231 (le reste).

**Test rouge** (`journal-entry-page.test.ts`) : le cas `:1907` affirme que « Total » « reste en dur » ; il s'inverse, et vérifie que `journal-entries-col-total` n'est toujours pas demandée. Cas neufs : titre, identifiant invalide et échec de lecture demandent leur clé.

**Manuel** : rien.

## § 2 — #1848 : les deux fenêtres de confirmation faites à la main

**Défaut.** *Contre-passer* (`J:1148-1235`) et *Supprimer* (`J:1238-1287`) sont des `div role="dialog"`. Le focus n'y entre pas et n'en est pas retenu ; Échap ne ferme pas.

**Correctif.** Employer `Dialog` de `$lib/components/ui/dialog`, comme `F/invoices/WriteOffDialog.svelte` : `Root`, `Content`, `Header`, `Title`, `Description`, `Footer`.

- L'ouverture reste **dérivée** de `reverseConfirm` et de `showDeleteConfirm`. `onOpenChange(false)` appelle `openReverse(null)` (qui efface aussi l'avis de transition réglée) ou remet `showDeleteConfirm` à faux.
- **Pas de fermeture pendant l'envoi** : une fenêtre fermée ferait croire à un abandon alors que l'écriture part. La garde se pose sur `Dialog.Content`, comme `WriteOffDialog.svelte:144-147`, avec `reversing` ou `deleting` : `escapeKeydownBehavior` et `interactOutsideBehavior` à `ignore`, `showCloseButton` à faux. **Ne rien faire dans `onOpenChange` ne suffit pas** : le composant relie `open` en interne et se ferme quoi que le parent décide.
- Les textes, les boutons et tous les `data-testid` restent. Les identifiants `reverse-confirm-desc` et `delete-confirm-desc` aussi : un test lit le premier (`:1742`). La description de la suppression porte deux paragraphes ; éviter un `p` dans un `p`.
- Garder la hauteur bornée et le défilement : l'avis d'une transition réglée peut être long.
- À la fermeture, le focus revient au bouton d'origine. Si l'écriture supprimée ou le bouton n'est plus là, ne rien forcer.
- Changer d'écriture (`loadEntry`) ferme les deux fenêtres, comme aujourd'hui.

**Test rouge** (`journal-entry-page.test.ts`) : pour chaque fenêtre, Échap et la croix ferment sans appel au serveur ; pendant un envoi retenu, ni Échap ni un clic à côté ne ferment, et la croix n'est plus là ; témoin : hors envoi, le même clic à côté ferme (modèle : `EntryDocuments.test.ts`, « un clic à côté ») ; le titre est bien le nom accessible. Les tests existants (`:449-632`, `:1748-1796`, `:1839`) lisent par `getByTestId` et `document` : le contenu passe dans un portail, adapter ceux qui lisent `container`.

**E2E** : relever les scénarios qui contre-passent ou suppriment ; les `data-testid` sont gardés. Un seul scénario change : `theme-couleurs.spec.ts:129` visait la carte sous le voile (`[role="dialog"] > div`) ; il vise la fenêtre elle-même (revue P1, M1).

**Manuel** : `conseils-d-utilisation-au-quotidien.tex:117` : retirer la parenthèse « une fenêtre faite à la main, comme celle d'annulation d'une écriture, le laisse atteignable tout de suite », qui devient fausse.

## § 3 — #2134 : la société non lue passe pour un réglage absent

**Défaut.** Un échec de `fetchCompanyCurrent()` est avalé.

- `R/journal-entries/+page.svelte:257-265` : le bandeau « Livres verrouillés » disparaît ; l'utilisateur saisit, puis est refusé.
- `R/accounts/+page.svelte:253-259` : les champs de devise disparaissent (`:1043`, `:1156`), comme si la société n'employait que le franc.

**Correctif.** Sur chaque page, un état `companyLoadError` et une fonction de lecture que *Réessayer* rappelle.

- Un `Notice` de ton `erreur` avec le bouton *Réessayer* en `action`, sur le modèle de l'avis de liste de la même page. Il se place **au-dessus** de la liste, qui reste affichée.
- Écritures : visible en mode liste, à la place du bandeau. Une lecture réussie l'efface.
- Plan comptable : au-dessus de l'arborescence. Dans les dialogues, rien de plus : l'avis est déjà à l'écran.
- La saisie reste possible : le serveur fait foi.
- Contrôler que `currencyFieldsForUpdate` n'envoie **aucun** champ de devise quand la société n'est pas lue, afin qu'une modification du nom ne touche pas la devise ; un test le fixe.
- Réponse tardive après *Réessayer* : la dernière lecture gagne.

Clés neuves :

| Clé | fr | de | it | en |
|---|---|---|---|---|
| `journal-entries-company-load-error` | Kesh n'a pas pu lire les réglages de la société : il ne peut pas dire si les livres sont verrouillés. | Kesh konnte die Einstellungen der Firma nicht lesen: Es kann nicht angeben, ob die Bücher gesperrt sind. | Kesh non ha potuto leggere le impostazioni della società: non può indicare se i libri sono bloccati. | Kesh could not read the company settings: it cannot tell whether the books are locked. |
| `accounts-company-load-error` | Kesh n'a pas pu lire les réglages de la société : les champs de devise ne sont pas affichés. | Kesh konnte die Einstellungen der Firma nicht lesen: Die Währungsfelder werden nicht angezeigt. | Kesh non ha potuto leggere le impostazioni della società: i campi della valuta non sono visualizzati. | Kesh could not read the company settings: the currency fields are not shown. |

Le bouton reprend `journal-entries-retry` et `accounts-retry`. Vérifier au catalogue les mots employés pour « société » et « verrouillé ».

**Test rouge** (les deux tests de page) : lecture en échec, l'avis paraît et la liste reste ; *Réessayer* réussit, l'avis part et le bandeau (ou la devise) paraît. Témoin : une société sans verrou n'affiche rien.

**Aussi, depuis la revue P1 (L1)** : la fiche d'une écriture lisait la société avec le même silence (`J:241-256`), et le bouton *Supprimer* d'une réévaluation y manquait sans explication. Même avis, même *Réessayer*, mêmes clés.

**Manuel** : `ecritures-comptables.tex`, au paragraphe du verrou de période : « Si Kesh ne peut pas lire ce réglage, la liste des écritures le dit et offre *Réessayer*. » `plan-comptable.tex`, § `sec:devise-compte` : la même phrase pour les champs de devise.

## § 4 — #1213 : un montant bordé d'espaces est refusé

**Défaut.** `readJournalAmount` (`F/journal-entries/balance.ts:110`) ne rogne pas : « 1250 » suivi d'une espace est « illisible », sans que le message nomme l'espace.

**Décision du Project Lead** : seules les espaces **avant et après** sont ôtées. Une espace **au milieu** reste refusée ; le message et le manuel le disent.

**Correctif.**

- `readJournalAmount` lit `raw.trim()`. `trim` ôte aussi l'espace insécable, la tabulation et le retour à la ligne : c'est ce qu'apporte un collage. Un champ fait seulement d'espaces est **vide**.
- `JOURNAL_AMOUNT_RE` ne change pas : « 1 234 » reste illisible.
- **Sites qui testent la chaîne brute**, à aligner, sinon un champ d'espaces serait vide pour l'un et rempli pour l'autre :
  - `classifyLine` (`balance.ts:246-247`) ;
  - `vat-lines.ts:340` (`:597` rogne déjà) ;
  - relire de même tout `=== ''` ou `new Big(` posé sur un montant **saisi** dans le dossier et dans `JournalEntryForm.svelte`.
- **À ne pas changer** : `isValidAmount` et `parseAmount` (`balance.ts:62`, `:69`), qui servent d'autres lecteurs et qu'un test fige ; `fx-lines.ts:376`, dont le montant vient du serveur.
- Commentaires de `balance.ts` qui disent « aucun rognage » : à récrire.
- **Portée** : la fonction sert aussi à l'assistant TVA, aux montants en devise, à la conversion et à l'éclatement d'une transaction bancaire (`TransactionSplitModal.svelte`). Elle sert encore au **prix unitaire d'une facture client** (`InvoiceForm.svelte:742`, `:1013`, `:1028`, `:1879`, `:2038-2051`, qui ne rognaient pas) et au montant en devise des soldes de départ (`opening-fx.ts:72`). Tous acceptent désormais la même saisie ; c'est voulu, une seule règle.
- **L'éclatement bancaire** : garder son refus demanderait une garde de plus dans `lireMontant` (`TransactionSplitModal.svelte:150`) et une seconde règle au manuel. Il suit donc la règle commune, sans changement de code. Il envoie `value.toFixed(2)` : le montant envoyé est juste.

**Messages.** Deux clés gagnent « sans espace entre les chiffres », après « chiffres » :

| Clé | fr | de | it | en |
|---|---|---|---|---|
| `journal-entry-form-amount-unreadable` | Montant illisible : chiffres sans espace entre eux, apostrophe des milliers (1'234), point ou virgule décimale, quatre décimales au plus. | Unlesbarer Betrag: Ziffern ohne Leerzeichen dazwischen, Apostroph als Tausendertrennzeichen (1'234), Punkt oder Komma als Dezimaltrennzeichen, höchstens vier Nachkommastellen. | Importo illeggibile: cifre senza spazi in mezzo, apostrofo delle migliaia (1'234), punto o virgola decimale, al massimo quattro decimali. | Unreadable amount: digits with no space between them, apostrophe for thousands (1'234), point or comma for decimals, at most four decimals. |
| `journal-entries-fx-amount-unreadable` | Montant en devise illisible ou ambigu : chiffres sans espace entre eux, apostrophe des milliers (1'234), point ou virgule décimale, quatre décimales au plus. | Fremdwährungsbetrag unlesbar oder mehrdeutig: Ziffern ohne Leerzeichen dazwischen, Tausender-Apostroph (1'234), Dezimalpunkt oder -komma, höchstens vier Dezimalstellen. | Importo in valuta illeggibile o ambiguo: cifre senza spazi in mezzo, apostrofo delle migliaia (1'234), punto o virgola decimale, al massimo quattro decimali. | Foreign amount unreadable or ambiguous: digits with no space between them, thousands apostrophe (1'234), decimal point or comma, at most four decimals. |

**Piège** : le repli français de la première clé est écrit à **quatre** endroits : `JournalEntryForm.svelte:1972`, `VatAssistant.svelte:544` et `:589`, et `lib/components/invoices/InvoiceForm.svelte:2059`. La garde des replis divergents exige qu'ils changent tous. Dans `InvoiceForm.svelte`, seul ce texte bouge ; l'Epic 70 et #1828 modifient ce fichier, le conflit éventuel est d'une ligne. La seconde clé : `fx-refusals.ts:122`.

L'éclatement (`reconciliation-split-error-amount-unreadable`) dit « sans signe ni espace » : le message **reste**. Il paraît aussi pour un signe, une lettre ou seize chiffres ; pour une espace, seulement si elle est entre les chiffres, où il dit vrai.

**Test rouge** (`balance.test.ts`) : « 1250 » bordé d'une espace, d'une insécable, d'une tabulation ou d'un retour à la ligne se lit 1250 ; « 1 234 » et sa variante insécable restent illisibles ; un champ d'espaces est vide, et sa ligne aussi.

**Cinq cas existants s'inversent**, avec leur commentaire ; l'écrire au Dev Agent Record :

- `balance.test.ts` : « 5 » précédé d'une espace (`:246`), « 5 » suivi d'un retour à la ligne (`:269`), « 1250 » précédé d'une espace (`:359`) ;
- `TransactionSplitModal.test.ts:797-798` : « 70 » précédé, puis suivi d'une espace. « 1 200.50 » (`:799`) reste refusé et reprend le contrôle du texte « sans signe ni espace ».

Un cas neuf à `fx-lines.test.ts` : pour un montant en devise bordé d'espaces, `foreignLineProblem` ne signale rien (rouge avant) et `lineToPayload` envoie « 12 ». Un cas à `unit-price.test.ts` : un prix bordé d'espaces part rogné et ne se signale pas. Un cas de composant : l'écriture s'enregistre et le montant envoyé est « 1250 ».

**Manuel** : `ecritures-comptables.tex:21`, compléter « une espace entre les milliers n'est pas admise » par « ; les espaces avant et après le montant sont ignorées ». `reconciliation-bancaire.tex:275` : remplacer « sans signe ni espace, pas même en tête ou en fin de saisie » par « sans signe~; une espace entre les chiffres est refusée, celles d'avant et d'après sont ignorées ».

## § 5 — #2227 : le prix unitaire d'un avoir est arrondi à l'écran

**Défaut.** `R/credit-notes/[id]/+page.svelte:241` affiche le prix par `formatCreditNoteTotal`, à deux décimales : 0.1250 se lit 0.13, et quantité fois prix ne donne plus le total de la ligne.

**Correctif.** `formatExactAmount` (`F/invoices/invoice-helpers.ts:92`) : deux décimales, quatre si le prix porte une fraction de centime. Les trois autres montants (`:264`, `:273`, `:280`) ne changent pas.

**Test rouge** (`credit-note-display-page.test.ts`) : `0.1250` s'affiche avec ses quatre décimales ; `12.5000` s'affiche `12.50`.

**Manuel** : `facturation.tex`, § `sec:avoirs` : « Le détail d'un avoir montre un prix qui porte une fraction de centime avec ses quatre décimales. »

## § 6 — #859 : le PDF d'un avoir n'est pas dans la langue du client

**Défaut.** `credit_notes.rs:414` construit les textes du PDF dans `state.config.locale`, la langue de l'**installation** ; les titres aussi (`:427-437`). La facture suit la langue du client, à défaut celle des documents de la société. Une facture et son avoir peuvent sortir en deux langues.

**Décision du Project Lead** : seul l'avoir est aligné. Le courriel de réinitialisation du mot de passe (`routes/auth.rs`, `send_password_reset`) part dans une issue à part.

**Correctif.**

```rust
let langue = resolve_language(&contact, &company);
let locale = kesh_i18n::Locale::from(langue.as_str());
```

- `resolve_language` (`invoice_email.rs:73`) est la règle de la facture ; on ne l'écrit pas une seconde fois. `contact` et `company` sont déjà chargés.
- `locale` remplace `state.config.locale` aux **trois** endroits. Taux et mentions de TVA suivent `build_i18n` : seule leur langue change, ni leur choix, ni un montant.
- **Les refus** (`CauseRefusPdf`) restent dans la langue de l'installation : ils s'adressent à l'utilisateur.
- **L'écriture comptable** de l'avoir reste dans la langue de la comptabilité.
- Commentaire à récrire : « La langue reste celle de l'installation (C-6-7…) ». Chercher `C-6-7` dans le dépôt.

**Pourquoi pas la langue figée de la facture** (`pdf_language`) : elle n'existe que si le PDF a été produit, et n'a pas de sens pour une facture dont le PDF d'origine vient d'un autre outil. La règle du client vaut toujours, et c'est déjà celle des rappels. Conséquence, à dire au manuel : si la langue du client change entre les deux, l'avoir prend la nouvelle et diffère de la facture figée. C'est voulu : on écrit au client dans sa langue d'aujourd'hui.

**Test rouge** (`invoice_pdf_e2e.rs`, près de `:561`) : installation en français.

1. Client en allemand : le texte du PDF porte « Gutschrift » et « Gutschriftnummer », pas « Avoir ».
2. Client sans langue, documents de la société en italien : « Nota di credito ».
3. Témoin : client et société en français, « Avoir ».
4. Un refus reste en français : client en allemand, avoir dont une ligne est plus haute qu'une page (`INVOICE_TOO_MANY_LINES_FOR_PDF` ; montage de `pdf_designation_of_45_rows_returns_400`, `invoice_pdf_e2e.rs:528`, par `seed_validated_invoice_with`, puis `avoir_de` : la route refuserait de valider un tel brouillon). C'est un témoin : vert avant comme après. Un contact sans adresse n'est **pas** refusé pour un avoir, et un contact retiré ne prouverait rien de la langue.

**Références de rendu** : `pdf_avant_apres_e2e.rs` crée un contact sans langue ; ses empreintes ne bougent que si la société de test n'est pas en français. À vérifier d'abord. `credit_notes.rs` est cité dans `SOURCES_DU_RENDU`, qui ne sert qu'à la capture manuelle : **ne rien recapturer**. `rendu_avant_apres.rs` ne passe pas par cette route.

**Manuel** :

- `facturation.tex:879` : « celle du client pour une facture, un avoir et un rappel ».
- `facturation.tex:1076` : ajouter « Un avoir n'est jamais figé : il prend la langue actuelle du client, même si sa facture a été figée dans une autre. »
- `premiers-pas.tex:194` : ajouter l'avoir à la liste des documents. `:195` : ne garder que « L'e-mail de réinitialisation du mot de passe suit la langue de l'installation. »
- `configuration.tex:209` (administration) : « Langue de l'installation : interface, messages d'erreur, e-mails ». Seul l'e-mail de réinitialisation la suit ; à préciser ainsi.

**#859 et sa fermeture** : l'issue porte deux défauts. Elle ne peut se fermer que si l'issue à part, pour le courriel, est ouverte d'abord. Sinon elle reste ouverte, réduite au courriel, et ne compte pas dans l'objectif de l'epic.

## Critères d'acceptation

1. **AC-1 (#2224, #2231)** : dans les quatre langues, la fiche d'une écriture n'a plus de texte français en dur parmi les six relevés ; la ligne des sommes dit « Total » en allemand, non « Betrag ».
2. **AC-2 (#1848)** : les deux fenêtres retiennent le focus, se ferment par Échap, la croix, un clic à côté ou *Annuler*, et par aucun moyen pendant l'envoi.
3. **AC-3 (#2134)** : une société non lue se dit sur les deux pages et sur la fiche d'une écriture, avec *Réessayer* ; la liste ou la fiche reste affichée. En modification, le champ de date suit la borne de la fiche, *Réessayer* pendant la saisie compris. Modifier un compte dans cet état ne change pas sa devise.
4. **AC-4 (#1213)** : les espaces avant et après un montant sont ignorées ; une espace au milieu est refusée, et le message le dit dans les quatre langues. L'éclatement bancaire suit la même règle, au code comme au manuel.
5. **AC-5 (#2227)** : un prix unitaire à fraction de centime s'affiche avec ses quatre décimales.
6. **AC-6 (#859)** : le PDF d'un avoir est dans la langue du client, à défaut celle des documents de la société. Aucun montant du PDF ne change.
7. **AC-7** : chaque issue a son commit et son test, vu rouge avant le correctif.
8. **AC-8** : les phrases de manuel ci-dessus sont écrites, dans les deux manuels ; aucun PDF n'est commité.
9. **AC-9** : aucune migration, aucun code d'erreur, route ni champ d'API neuf.

## Recoupements

- **Epic 41** (pièces) et **TVA** : `J` et `R/journal-entries/+page.svelte` portent déjà leurs ajouts dans cette branche. Un travail encore ouvert d'un contributeur sur ces fichiers est à vérifier avant de commencer.
- **Epic 70 et #1828** : `InvoiceForm.svelte`, une ligne (§ 4). `pdf.rs` n'est pas touché.
- **TVA** : `credit_notes.rs` est un fichier de rendu qu'elle modifie aussi ; le § 6 n'y change que la langue.
- **120-4a** : aucun fichier de production commun, hors catalogues et manuel.

## Tâches

- [x] T1 — § 1 (deux commits), puis § 2.
- [x] T2 — § 3, § 4, § 5 (un commit chacun).
- [x] T3 — § 6 (un commit), avec les tests d'intégration.
- [x] T4 — Catalogues : sept clés neuves, deux textes changés, quatre langues. Recompter `sitesTotal` de `i18n-keys.test.ts` **depuis la garde**.
- [x] T5 — `notice-inventory.test.ts` : `journal-entries/+page.svelte` et `accounts/+page.svelte` passent de 1 à 2, avec un commentaire qui cite l'issue.
- [x] T6 — `i18n-libelle-en-dur.test.ts` et `i18n-repli-divergent-actif.test.ts` : relire les relevés, ne pas ajuster un nombre sans nommer la cause.
- [x] T7 — Manuel : phrases des § 2 à 6. Relire avec `textes_coherents.rs`.
- [ ] T8 — Recette visuelle, sur données de démonstration : les deux fenêtres (dont une contre-passation avec avis de transition), les deux avis du § 3, la fiche en allemand, l'avoir en allemand.
- [ ] T9 — Gate complet et E2E sur la tête finale de la 0.32.0 (`credit_notes.rs` est du Rust).

## Notes de version (à reprendre au CHANGELOG)

- Le PDF d'un avoir est dans la langue du client, à défaut celle des documents de la société, et non plus dans celle de l'installation. Un avoir déjà émis se retélécharge lui aussi dans cette langue ; aucun montant ne change (#859).
- Un montant collé avec une espace avant ou après est accepté dans une écriture, dans l'éclatement d'une transaction bancaire et au prix unitaire d'une facture client ; une espace entre les chiffres reste refusée, et le message le dit (#1213).
- La liste des écritures, la fiche d'une écriture et le plan comptable disent quand les réglages de la société n'ont pas pu être lus, au lieu de cacher le verrou des livres ou les champs de devise (#2134).
- Les fenêtres *Contre-passer* et *Supprimer* d'une écriture se ferment avec Échap et gardent le clavier (#1848).
- Le détail d'un avoir montre un prix unitaire à fraction de centime avec ses quatre décimales (#2227).
- La fiche d'une écriture est entièrement traduite (#2224, #2231).

## Angles morts assumés

- § 4 : les autres champs de montant (hors ceux que nomme la portée) rognaient déjà la saisie ; leur message (`common-amount-unreadable`) ne parle pas de l'espace du milieu et ne change pas.
- § 5 : la quantité d'un avoir s'affiche déjà sans zéros inutiles ; rien à changer.
- § 6 : le nom du fichier téléchargé reste « avoir-… » dans toutes les langues.
- § 6 : un avoir déjà envoyé dans l'ancienne langue se retélécharge dans la nouvelle ; seul le texte diffère, aucun montant.

## Questions au Project Lead

Aucune qui bloque. À faire par l'orchestrateur : ouvrir l'issue du courriel de réinitialisation **avant** de fermer #859.

## Dev Agent Record

### Agent Model Used

Opus 5.6 (`claude-opus-5-6`), mode « écrire d'abord ».

### Debug Log References

Tout ce qui suit a tourné sur le serveur d'exécution. Les verts sont à `d61a56130`, qui porte le dernier code de production (`0aae241b0`).

- **Frontend** : contrôle des types, garde i18n, Vitest complet (12635 réussis) et construction : verts.
- **E2E ciblé** : 106 réussis, 7 passés outre, 0 échec. Les 7 l'étaient avant la story, qui ne touche pas ces fichiers : six `test.skip` de `journal-entries.spec.ts` (l. 339, 340, 867, 897 à 899), et les captures de `credit-note-unknown-outcome.spec.ts`, qui demandent `KESH_CAPTURE_DIR`.
- **Rust ciblé** : les cinq binaires qui rendent un PDF d'avoir (78 réussis, 2 ignorés), `textes_coherents`, `mcp_matrice_manuel` et `configuration_transmise` (124), la garde du manuel de `kesh-db` (1), `kesh-i18n` (46), `cargo fmt`, clippy de `kesh-api` : verts.
- **Pas encore joués** : gate complet et E2E sur la tête finale de la 0.32.0 ; recette visuelle. L'E2E ciblé ne comprenait pas `theme-couleurs.spec.ts`, modifié par la revue P1 (M1), ni d'autres scénarios qui ouvrent les fenêtres converties ou les justificatifs (`vat-mode-transition`, `entry-pieces`, `fiscal-year-closing-journey`, `reconciliation-vat-liability`) : à lire en premier dans l'E2E complet.

**Rouges vus, au commit de test, avant le correctif (AC-7)** :

| Issue | Commit de test | Rouges |
|---|---|---|
| #2224 | `99e4cfa31` | 1 |
| #2231 | `ab715c81c` | 109 sur 111 : les trois cas neufs, et tous ceux dont le montage attend le titre « Écriture n° 12 » avec son espace |
| #1848 | `4fd8324ad` | 8 |
| #2134, les deux pages | `f4518bb81` | 5 |
| #2134, la fiche (revue P1) | `6356158d2` | 2 |
| #2134, la saisie (revue P2) | `86354d0c5` | 2 |
| #1213 | `8c0ef7642` | 20, dans cinq fichiers |
| #2227 | `d03088f54` | 1 |
| #859 | `aced92e00` | 2 ; les deux témoins (avoir en français, refus) sont verts, comme prévu |

Au correctif `066b8688e`, le rejeu montre aussi rouge le test des justificatifs : c'est le défaut H1 de la revue P1, réparé par `9d38f6946`.

**Mutations : 17 jouées, 16 tuées, 1 survivante.** Chaque rouge vient de l'assertion visée, lue au journal, jamais d'une erreur de compilation. Chaque source a été restaurée puis touchée ; les tests rejoués ensuite sont verts (7 en Rust, 334 au frontend).

- Tuées : rognage retiré, rognage étendu à l'intérieur du nombre, champ d'espaces non vide pour `classifyLine` ; comparaison de `companySeq` retirée (trois pages) ; borne non suivie par la saisie, borne effacée par un échec ; justificatifs retirés ; garde d'Échap, du clic à côté et de la croix ; prix de l'avoir au centime ; avoir dans la langue de l'installation, langue du client ignorée, langue de la société ignorée.
- **Survivante** : le `.trim()` de `lineChf` (`vat-lines.ts`). Il ne joue que pour une ligne en devise, dont le débit et le crédit en CHF sont calculés et jamais saisis : ils ne portent pas d'espace. Aucun test ne le tient ; il est là pour que la règle soit la même partout.

### Completion Notes List

- Un commit de test puis un commit de correctif par issue : #2224, #2231, #1848, #2134, #1213, #2227, #859. Textes dans les quatre langues, manuel dans le même commit.
- T1 à T7 faites. `sitesTotal` = 6698 (6687 + 11), confirmé par la garde. T6 : les deux gardes sont vertes sans qu'aucun nombre y change. T8 (recette visuelle) reste à faire ; T9 : gate complet et E2E sur la tête finale de la 0.32.0.
- Écart (§ 3) : l'étiquette `sec:devise-compte` est dans `comptabilite-multi-devises.tex`, non dans `plan-comptable.tex`. La phrase y est.
- Écart (§ 3) : `accounts-page.test.ts` simulait une société en échec ; il en rend une au franc seul, faute de quoi l'avis neuf ajouterait une alerte aux tests qui en cherchent une.
- Écart (§ 1) : `i18nMsg` ne formate pas les nombres ; la précaution sur le numéro passé en chaîne est sans effet, et sans dommage.
- Écart (§ 4) : le manuel de la facture (`facturation.tex`, prix d'une ligne) dit aussi que les espaces du bord sont ignorées ; la fiche ne le demandait pas.
- Tests verts avant comme après (témoins) : renommer un compte en devise sans la société, société sans verrou ou au franc seul, avoir en français, refus d'un avoir dans la langue de l'installation.
- Revue P1 : la fiche d'une écriture dit elle aussi que la société n'a pas pu être lue (L1), avec son test et le manuel.

### File List

- `crates/kesh-api/src/routes/credit_notes.rs`
- `crates/kesh-api/tests/invoice_pdf_e2e.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `docs/manual/fr/chapitres/administration/configuration.tex`
- `docs/manual/fr/chapitres/utilisateur/comptabilite-multi-devises.tex`
- `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex`
- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex`
- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/ui/notice-inventory.test.ts`
- `frontend/src/lib/features/invoices/unit-price.test.ts`
- `frontend/src/lib/features/journal-entries/JournalEntryForm.create.test.ts`
- `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`
- `frontend/src/lib/features/journal-entries/VatAssistant.svelte`
- `frontend/src/lib/features/journal-entries/balance.test.ts`
- `frontend/src/lib/features/journal-entries/balance.ts`
- `frontend/src/lib/features/journal-entries/fx-lines.test.ts`
- `frontend/src/lib/features/journal-entries/fx-refusals.ts`
- `frontend/src/lib/features/journal-entries/vat-lines.ts`
- `frontend/src/lib/features/reconciliation/TransactionSplitModal.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/routes/(app)/accounts/+page.svelte`
- `frontend/src/routes/(app)/accounts/accounts-currency.test.ts`
- `frontend/src/routes/(app)/accounts/accounts-page.test.ts`
- `frontend/src/routes/(app)/credit-notes/[id]/+page.svelte`
- `frontend/src/routes/(app)/credit-notes/[id]/credit-note-display-page.test.ts`
- `frontend/src/routes/(app)/journal-entries/+page.svelte`
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`
- `frontend/src/routes/(app)/journal-entries/[id]/journal-entry-page.test.ts`
- `frontend/src/routes/(app)/journal-entries/journal-entries-list-page.test.ts`
- `frontend/tests/e2e/theme-couleurs.spec.ts`

## Change Log

| Date | Auteur | Changement |
|---|---|---|
| 2026-12-28 | Opus 5.6 | Rédaction, prémisses lues au code (`35b3704f0`). Sept issues retenues : #1848, #2134, #2224, #2231, #2227, #1213, #859 (l'avoir seulement). Aucune déjà corrigée. Sorti du lot : le courriel de réinitialisation de #859, pour une issue à part. |
| 2026-12-28 | Opus 5.6 | Validation, passe 1 (complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW, tous remédiés après relecture au code : M1 (garde de fermeture sur `Dialog.Content`), M2 (l'éclatement bancaire suit la règle commune : tests inversés nommés, manuel corrigé), L1 et L2 (sites à ne pas changer), L3 (refus testé par une ligne trop haute), L4 (cinq modules), L5 (langue actuelle du client gardée, écrite au manuel), L6 (note de version), L7 (tests « n°12 »). |
| 2026-12-28 | Opus 5.6 | Validation, passe 2 (ciblée sur la remédiation de la passe 1) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, validation terminée. Les quatre reportés à l'étape 0 du développement, relus au code : L1 (le prix unitaire d'une facture client suit la règle ; le relevé des appelants y ajoute le montant en devise des soldes de départ), L2 (montage du refus d'un avoir), L3 (quand paraît le message de l'éclatement), L4 (témoin du clic à côté, nommé dans l'AC-2). |
| 2026-12-28 | Opus 5.6 | Développement, mode « écrire d'abord » : sept issues écrites, tests, textes et manuel compris. Rien n'est compilé ni exécuté ; rouges, verts, gates et recette visuelle à venir. |
| 2026-12-28 | Opus 5.6 | Revue de code, passe 1 (complète) : 0 CRITICAL, 1 HIGH, 1 MEDIUM, 2 LOW, tous remédiés, sans compiler : H1 (le dialogue des justificatifs, perdu par le commit de #1848, est rétabli ; ce commit recomparé à la base, aucune autre perte), M1 (`theme-couleurs.spec.ts` vise la fenêtre), L1 (la société non lue se dit aussi sur la fiche d'une écriture), L2 (doublon retiré). |
| 2026-12-28 | Opus 5.6 | Revue de code, passe 2 (ciblée) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, remédiés sans compiler : L1 (*Modifier* relit la société par la lecture de la page, seule source ; un échec se dit et garde la borne déjà lue, *Réessayer* met à jour la saisie ouverte), L2 (AC-3 et note de version nomment la fiche d'une écriture). |
| 2026-12-28 | Opus 5.6 | Revue de code, passe 3 (ciblée sur la remédiation de la passe 2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW. Rouges, verts ciblés et mutations joués et consignés : 17 mutations, 16 tuées, 1 survivante déclarée. Reste la recette visuelle ; gate complet et E2E sur la tête finale de la 0.32.0. |
