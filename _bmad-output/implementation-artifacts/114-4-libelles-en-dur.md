# Story 114-4 : libellés en dur et commentaires du frontend (9 issues : 8 fermes, 1 conditionnelle)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5), workflow `bmad-create-story` sans interaction, code lu dans le worktree `kesh-114-4` (branche `story/114-4-libelles-en-dur`, partie de `origin/epic/114-nettoyage`, tête `12fb3148e`, kickoff de l'epic). Sources : fichier d'epic `_bmad-output/planning-artifacts/epic-114-nettoyage.md` § 114-4 ; notes de tri `kesh-gate-logs/e114/verif-D.md` ; les neuf issues relues par `gh issue view` (lecture seule) ; chaque prémisse cherchée au code. **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : textes (quatre locales), commentaires ; **aucune règle métier, aucune migration, aucun changement du contrat de l'API**. Release visée : v0.29.1.*

## Story

En tant qu'utilisateur de Kesh qui travaille en allemand, en italien ou en anglais,
je veux que le formulaire de profil bancaire, la page *Utilisateurs* et la page *Carnet d'adresses* soient entièrement traduits, et que les aides du profil CSV ne citent aucune banque,
afin de lire chaque écran dans la langue de l'installation, sans mot français égaré ni nom d'entreprise.

En tant que développeur, je veux que trois commentaires périmés (`already-booked.ts`, `local-date-guard.test.ts`, `GroupSettlementModal`) disent ce que fait le code.

## Questions au Project Lead (ouvertes ; la fiche ne tranche pas)

- **Q1 — #1777, messages construits en script de la page Utilisateurs.** L'issue (découpée de #339, « libellés français en dur dans le balisage ») liste le balisage. La page porte aussi **19 messages en dur dans le script** (validation, toasts, erreurs : `routes/(app)/users/+page.svelte:145, 148, 151, 171, 177, 182, 204, 218, 224, 226, 228, 233, 251, 257, 259, 264, 283, 299, 306`, relevés au `grep` ce jour). Le précédent de la 112-5a les a tracés à part (#2202 pour les factures). **Recommandation : les inclure dans cette story** (même fichier, même domaine de clés `users-*`, mêmes gates ; la page devient entièrement traduite et aucune issue de plus ne s'ouvre). **Sans réponse avant le développement** : hors fiche, et l'orchestrateur ouvre une issue « Page Utilisateurs : messages construits en script en français » (P4).
- **Q2 — #2206, la garde des noms de trois lettres.** La condition du kickoff est **non remplie au code** (§ 3) : la garde G26 ne voit pas « UBS » faute de plancher, mais l'abaisser à trois lettres avec l'empreinte de ce nom ferait rougir **121 fichiers versionnés** hors exclusions (manuels, tests Vitest, specs E2E, commentaires), tous hors des fichiers de la story. Et il faut d'abord savoir si un **nom de banque cité en exemple** tombe sous la règle (G26 : « pour le comparer ou le juger »). **Recommandation** : corriger ici les **seules aides** (quatre locales et replis), qui n'ont besoin d'aucun nom (le manuel donne déjà l'exemple sans nom, `import-bancaire.tex:125-160`) ; fermer #2206 sur ces textes, la part « garde » écrite comme angle mort au Change Log de la story ; si Guy veut « UBS » banni de partout, une issue neuve et une story propre (121 fichiers).
- **Q3 — titre d'onglet de la page Contacts.** `contacts/+page.svelte:1032` écrit `Contacts — Kesh` ; le `h1` et le menu disent « Carnet d'adresses » (`contacts-page-title`, `nav-contacts`). **Recommandation** : réemployer `contacts-page-title` (l'onglet devient « Carnet d'adresses — Kesh », comme `reconciliation/+page.svelte:55` réemploie le titre de sa page) ; sinon une clé neuve `contacts-tab-title = Contacts` (et `Kontakte`, `Contatti`, `Contacts`).

## Ce qui se lit au code (tête `12fb3148e`)

| Issue | Prio | Constat relu au code | Décision |
|---|---|---|---|
| **#1776** | P4 | Vrai : `lib/features/bank-import/BankProfileForm.svelte` porte **10** textes en dur : `:221` `; (point-virgule)`, `:222` `, (virgule)`, `:223` `\t (tabulation)`, `:251` `— Auto-détection —`, `:327` `date`, `:342` `débit`, `:356` `crédit`, `:371` `montant`, `:386` `référence`, `:390` `détails`. `UTF-8` et `ISO-8859-1` (`:252-253`) sont des noms de jeux de caractères : restent. Les numéros de l'issue (`:185…:309`) sont décalés. | **ferme** (§ 1) |
| **#2210** | P4 | Vrai pour les quatre légendes (`:327, :342, :356, :371`, sous-ensemble de #1776). **Prémisse partielle inexacte** : l'avis d'erreur (`avisChamp`, `:160-166`) n'affiche que `bank-import-profile-errors-integer-required` (`:100-103`), **sans reprendre la légende** ; le mélange des langues n'existe que pour un lecteur d'écran (nom accessible `montant` + description `Geben Sie eine ganze Zahl ein.` reliée par `aria-describedby`). Le remède (quatre clés de légende) reste juste. | **ferme**, traitée avec #1776 |
| **#1777** | P4 | Vrai, **recompté** : `routes/(app)/users/+page.svelte` n'a que cinq appels `i18nMsg` ; **48 textes en dur dans le balisage** (§ 2), au lieu des 9 que l'issue liste (`:297…:504`, décalés). La 113-3 ne touche pas ce fichier (vérifié au kickoff). | **ferme** (§ 2 ; script sous Q1) |
| **#1531** | P4 | Réduit, vrai : `contacts/+page.svelte:1268-1269` et `users/+page.svelte:421-422` écrivent `Précédent` / `Suivant` ; **la plage voisine aussi** (`contacts:1265` `{pageStart}-{pageEnd} sur {total}`, `users:419` `… sur {total}`). La liste des factures emploie le composant `Pagination` (commentaire de l'issue). Les clés `common-previous`, `common-next`, `common-pagination-range` existent dans les quatre catalogues (`fr-CH/messages.ftl:1258-1261`, autres `:1181-1184`). | **ferme** (§ 2, variante simple : clés seules) |
| **#1779** | P4 | Réduit, vrai : `contacts/+page.svelte:1110` et `:1124` `<option value="false">Non</option>` (les « Oui » voisins passent par `contact-form-is-client`/`-supplier`). **Recompte** : deux sites de plus sur la même page, hors de l'issue : `:1032` `<title>Contacts — Kesh</title>` (Q3) et `:1138` bouton `Réinitialiser`. Écartés, avec motif : `payment-batches/[id]/+page.svelte` `EndToEndId` (terme de la norme ISO 20022, identique dans toutes les langues) et `login/+page.svelte` `Kesh` (nom propre). | **ferme** (§ 2) |
| **#1092** | P4 | Vrai : `lib/features/reconciliation/already-booked.ts:8-10` « Une seule condition pour les deux : une ligne » (ligne coupée court) ; « les deux » ne désigne plus rien depuis que quatre gestes (`:7-8`) passent par la garde. Le reste de l'en-tête (le geste hors garde *Rattacher*, `:11-13`) est déjà juste (commentaire de la campagne). | **ferme** (§ 4) |
| **#1128** | P4 | Vrai : `lib/shared/utils/local-date-guard.test.ts:96-97` dit que la borne du verrou « prend la veille de `todayLocal` » ; le code prend `dayBefore(todayInZurich())` (`routes/(app)/settings/+page.svelte:839` et `:841`). Le chemin de l'issue (`lib/shared/`) est faux, la ligne aussi. Le décompte « sept entrées » (`:95`) est juste : `ALLOWLIST` (`:99`) a 7 entrées (recompté). | **ferme** (§ 4) |
| **#1451** | P4 | Vrai : « le parent relit … dès qu'aucune modale n'est ouverte » à `GroupSettlementModal.svelte:109` et `:916-918`, et `GroupSettlementModal.test.ts:1263-1264` ; le parent attend en fait `reloadMustWait()` = `anyModalOpen() \|\| busy` (`ReconciliationProposals.svelte:510-513`), et la fin d'un lot ne relit pas (`:532-543`, « jamais à la fin d'un lot »). Lignes de l'issue (`:91, :671, :1137`) décalées. | **ferme** (§ 4) |
| **#2206** | P4 | Vrai, et **en-CH aussi** (l'issue dit trois locales) : « UBS » dans `bank-import-profile-labels-header-row-count-help`, `-debit-sign-negative`, `-col-currency-help` : `fr-CH/messages.ftl:1845, 1848, 1852` ; `de-CH`, `it-CH`, `en-CH` `:1756, 1759, 1763` ; replis `BankProfileForm.svelte:276, 319, 408`. G26 : `LONGUEUR_MIN_D_UN_NOM = 4` (`crates/kesh-api/tests/textes_coherents.rs:4145`) ; l'empreinte de `ubs` n'est pas dans `EMPREINTES_DE_TIERS` (`:4110`, 19 entrées ; SHA-256 calculé ce jour, absent). | **conditionnelle** (§ 3, Q2) |

**Sorties** : aucune. Les neuf issues se vérifient au code ; aucune ne demande de règle métier, de migration ni de changement d'API (liste « stories de correction » vide).

## § 1 — #1776 et #2210 : `BankProfileForm.svelte`

Dix clés neuves, domaine `bank-import-profile-labels-*` (le fichier vit sous `lib/features/bank-import/` : `lint-i18n-ownership` impose ce préfixe). **La valeur fr-CH reprend le texte actuel à l'identique** : le manuel (`import-bancaire.tex:231, 254`, « date, montant, débit, crédit », « référence, détails ») et les E2E en français ne changent pas.

| Site | Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|---|
| `:221` | `bank-import-profile-labels-field-separator-semicolon` | `; (point-virgule)` | `; (Strichpunkt)` | `; (punto e virgola)` | `; (semicolon)` |
| `:222` | `bank-import-profile-labels-field-separator-comma` | `, (virgule)` | `, (Komma)` | `, (virgola)` | `, (comma)` |
| `:223` | `bank-import-profile-labels-field-separator-tab` | `\t (tabulation)` | `\t (Tabulator)` | `\t (tabulazione)` | `\t (tab)` |
| `:251` | `bank-import-profile-labels-encoding-auto` | `— Auto-détection —` | `— Automatische Erkennung —` | `— Rilevamento automatico —` | `— Auto-detect —` |
| `:327` | `bank-import-profile-labels-col-date` | `date` | `Datum` | `data` | `date` |
| `:342` | `bank-import-profile-labels-col-debit` | `débit` | `Soll` | `dare` | `debit` |
| `:356` | `bank-import-profile-labels-col-credit` | `crédit` | `Haben` | `avere` | `credit` |
| `:371` | `bank-import-profile-labels-col-amount` | `montant` | `Betrag` | `importo` | `amount` |
| `:386` | `bank-import-profile-labels-col-reference` | `référence` | `Referenz` | `riferimento` | `reference` |
| `:390` | `bank-import-profile-labels-col-details` | `détails` | `Details` | `dettagli` | `details` |

Points d'exécution :

- **`\t`** : en Fluent, la barre oblique inverse d'un texte est littérale (`\t (tabulation)` s'affiche tel quel, comme aujourd'hui) ; dans le repli JavaScript, l'écrire `'\\t (tabulation)'`, sinon le repli porte une vraie tabulation et diverge du catalogue (garde de parité des replis).
- Vocabulaire allemand et italien : celui du catalogue voisin, « Soll/Haben » (`de-CH:1757, 1761`) et « Dare/Avere » (`it-CH:1757, 1761`), en minuscules comme les autres légendes de la locale (`valuta (facoltativa)`).
- L'avis d'erreur ne change pas (`:100-103`) : il ne reprend pas la légende (constat de #2210). Le nom accessible du champ devient traduit par la légende, ce qui règle le mélange vu par un lecteur d'écran.

## § 2 — #1777, #1531, #1779 : pages Utilisateurs et Carnet d'adresses

Ces deux fichiers sont sous `routes/` : `lint-i18n-ownership` ne les contrôle pas ; on garde quand même les préfixes de leur page (`users-*`, `contact-*`/`contacts-*`) et les clés `common-*` existantes. Valeur fr-CH = texte actuel, sauf la plage (« – » au lieu de « - » à la page Contacts, typographie du composant `Pagination`).

**Page Utilisateurs (#1777 : 48 textes du balisage ; #1531 : 3)**, relevé ce jour sur `routes/(app)/users/+page.svelte` :

| Lignes | Texte | Clé |
|---|---|---|
| `:337`, `:341` | `Utilisateurs` (onglet, `h1`) | **neuve** `users-page-title` (l'onglet garde ` - Kesh` hors de la clé) |
| `:344`, `:432` | `Nouvel utilisateur` (bouton, titre du dialogue) | **neuve** `users-new` |
| `:350` | `Chargement…` | `common-loading` |
| `:365`, `:437` | `Nom d'utilisateur` | **neuve** `users-username` |
| `:366`, `:455`, `:491` | `Rôle` | **neuve** `users-role` |
| `:367` | `Statut` | **neuve** `users-col-status` |
| `:368` | `Créé le` | **neuve** `users-col-created-at` |
| `:369` | `Actions` | `common-actions` |
| `:379` | `Vous` | **neuve** `users-current-badge` |
| `:386`, `:388` | `Actif`, `Désactivé` | **neuves** `users-status-active`, `users-status-disabled` |
| `:394`, `:397`, `:401` | `aria-label="Modifier {user.username}"`, `"Réinitialiser le mot de passe de {…}"`, `"Désactiver {…}"` | **neuves** `users-action-edit`, `users-action-reset-password`, `users-action-disable`, chacune avec `{ $username }` |
| `:410` | `Aucun utilisateur trouvé.` | **neuve** `users-empty` |
| `:433` | `Créez un nouveau compte utilisateur.` | **neuve** `users-create-description` |
| `:441` | `Mot de passe` | **neuve** `users-password` |
| `:445`, `:558` | `Confirmer le mot de passe` | **neuve** `users-password-confirm` |
| `:450`, `:505` | `Email (optionnel)` | **neuve** `users-email-optional` |
| `:452` | `Permet la réinitialisation du mot de passe par email.` | **neuve** `users-email-help` |
| `:507` | `… Vider le champ supprime l'email.` | **neuve** `users-email-help-edit` (texte entier) |
| `:472`, `:515`, `:536`, `:566` | `Annuler` | `common-cancel` |
| `:475` | `'Création…' : 'Créer'` | `common-creating`, `common-create` |
| `:486` | `Modifier « {editUser?.username} »` | **neuve** `users-edit-title` (`{ $username }`) |
| `:487` | `Modifiez le rôle ou le statut de cet utilisateur.` | **neuve** `users-edit-description` |
| `:511` | `Compte actif` | **neuve** `users-active-account` |
| `:518` | `'Enregistrement…' : 'Enregistrer'` | `common-saving`, `common-save` |
| `:529` | `Désactiver « {…} » ?` | **neuve** `users-disable-title` |
| `:531` | `Cette action désactivera le compte. …` | **neuve** `users-disable-description` |
| `:539` | `'Désactivation…' : 'Désactiver'` | **neuves** `users-disabling`, `users-disable-submit` |
| `:549` | `Réinitialiser le mot de passe de « {…} »` | **neuve** `users-reset-title` |
| `:550` | `Définissez un nouveau mot de passe pour cet utilisateur.` | **neuve** `users-reset-description` |
| `:554` | `Nouveau mot de passe` | **neuve** `users-new-password` |
| `:569` | `'Réinitialisation…' : 'Réinitialiser'` | **neuves** `users-resetting`, `users-reset-submit` |
| `:419` (#1531) | `{offset + 1}–{…} sur {total}` | `common-pagination-range` (`from`, `to`, `total`) |
| `:421`, `:422` (#1531) | `Précédent`, `Suivant` | `common-previous`, `common-next` |

Décompte (périmètre : textes du balisage de `users/+page.svelte`, chaque branche d'un ternaire comptée) : 48 pour #1777 (vérification : 17 hors dialogues dont la plage, moins la plage = 16 ; dialogues 11 + 9 + 5 + 7 = 32) et 3 pour #1531. **30 clés neuves `users-*`**, à recompter au développement. Le libellé des rôles passe déjà par `userRoleLabel` (`shared/utils/role-label.ts`) : rien à faire. Les deux entrées de `ALLOWLIST_INSTANTS` de `local-date-guard.test.ts` qui nomment ce fichier (fragments `` `new Date(iso)` le `` et `if (isNaN(new Date(iso).getTime())) return '—';`) ne doivent pas être touchées : ne pas modifier `formatDate`.

**Page Carnet d'adresses (#1779 : 4 ; #1531 : 3)**, `routes/(app)/contacts/+page.svelte` :

| Lignes | Texte | Clé |
|---|---|---|
| `:1110`, `:1124` (#1779) | `Non` (options des filtres Client et Fournisseur) | **neuve** `contact-filter-no` (`Nein`, `No`, `No`) |
| `:1138` (#1779, recompte) | `Réinitialiser` | **neuve** `contact-filter-reset` (patron : `journal-entries-filter-reset`) |
| `:1032` (#1779, recompte) | `Contacts — Kesh` | `contacts-page-title` (Q3) |
| `:1265` (#1531) | `{pageStart}-{pageEnd} sur {total}` | `common-pagination-range` |
| `:1268`, `:1269` (#1531) | `Précédent`, `Suivant` | `common-previous`, `common-next` |

**Italien** : registre « voi » pour les phrases qui s'adressent à l'utilisateur (`Create un nuovo account utente.`, `Definite una nuova password…`, `Modificate il ruolo…`), règle de la 58-4.

**Hors fiche** (Q1) : les 19 messages du script de la page Utilisateurs.

## § 3 — #2206 (conditionnelle) : les aides du profil CSV

**Condition du kickoff** : « abaisser le plancher `LONGUEUR_MIN_D_UN_NOM` de `textes_coherents.rs` sans faux positif, sinon la seule correction des catalogues ». **État au code ce jour** : l'empreinte de `ubs` n'est pas dans la liste ; l'y mettre avec un plancher à 3 rendrait 121 fichiers en faute (`grep -rlw UBS` hors `node_modules`, `target`, `_bmad-output`, `_bmad`, `.claude` : **121**), dont les manuels (`plan-comptable.tex:59`, `comptes-bancaires.tex:21`, `mise-a-jour-de-kesh.tex:689, 725`) et des dizaines de tests : la condition **n'est pas remplie**. Étape 0 : rejouer ce `grep` ; s'il rend toujours des fichiers hors des aides, **seule la correction des textes** se fait (Q2), et `textes_coherents.rs` n'est pas touché.

Textes neufs (quatre locales, replis identiques à `BankProfileForm.svelte:276, 319, 408`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `…-header-row-count-help` | `Ligne de titres comprise ; les lignes vides ne comptent pas. Exemple : huit lignes de présentation et la ligne de titres font 9.` | `Einschliesslich der Titelzeile; leere Zeilen zählen nicht. Beispiel: acht Vorspannzeilen und die Titelzeile ergeben 9.` | `Riga dei titoli compresa; le righe vuote non contano. Esempio: otto righe di presentazione e la riga dei titoli fanno 9.` | `Title line included; blank lines do not count. Example: eight preamble lines and the title line make 9.` |
| `…-debit-sign-negative` | `Débits écrits avec un signe moins (−500.00)` | `Belastungen mit Minuszeichen (−500.00)` | `Addebiti scritti con il segno meno (−500.00)` | `Debits written with a minus sign (−500.00)` |
| `…-col-currency-help` | `Colonne qui porte la devise de chaque ligne. Sans elle, le relevé est supposé en francs suisses (CHF).` | `Spalte mit der Währung jeder Zeile. Ohne sie wird der Auszug in Schweizer Franken (CHF) angenommen.` | `Colonna che riporta la valuta di ogni riga. Senza di essa, l’estratto è considerato in franchi svizzeri (CHF).` | `Column holding each line’s currency. Without it, the statement is assumed to be in Swiss francs (CHF).` |

L'exemple « huit lignes de présentation, 9 » est celui du manuel (`import-bancaire.tex:129, 160`), et le libellé du sens des débits y est déjà sans nom (`import-bancaire.tex` § *Régler le sens des montants*). Les commentaires de code qui nomment la banque (`bank-profile.types.ts:18`, `BankImportUpload.svelte:382`) ne s'affichent pas et sont hors des fichiers de la story : ils restent (Q2).

## § 4 — #1092, #1128, #1451 : commentaires

- **#1092** (`already-booked.ts:8-10`) : remplacer « Une seule condition pour les deux : une ligne / est signalée si et seulement si elle porte un avertissement. » par **« Une seule condition pour ces quatre gestes : une ligne est signalée si et seulement si elle porte un avertissement. »** (une ligne pleine, sans coupure).
- **#1128** (`local-date-guard.test.ts:96-97`) : « elle prend la veille de `todayLocal`, le serveur jugeant au jour de Zurich » → **« elle prend `dayBefore(todayInZurich())`, le serveur jugeant au jour de Zurich »**. Ne pas toucher `:10` (règle générale, juste) ni le décompte « sept entrées » (juste).
- **#1451** (`GroupSettlementModal.svelte:109`, `:916-918` ; `GroupSettlementModal.test.ts:1263-1264`) : reformuler comme `ReconciliationProposals.svelte:510-543` : **« le parent relit sa liste dès que rien ne retient la relecture — aucune modale ouverte, aucun lot *Accepter*/*Rejeter* en cours (`reloadMustWait()`) ; la fin d'un lot ne relit pas, le règlement attend la relecture suivante »**. Aucun changement de comportement.

## Critères d'acceptation

1. **AC1 (#1776, #2210)** : `BankProfileForm.svelte` ne porte plus aucun des dix textes du § 1 en texte de balise ; les dix clés existent dans les quatre catalogues ; repli = valeur fr-CH ; rendu en en-CH, les légendes des colonnes sont anglaises.
2. **AC2 (#1777)** : `users/+page.svelte` ne porte plus aucun des 48 textes du § 2 (balisage et `aria-label`) ; clés neuves dans les quatre catalogues, replis = fr-CH. Si Q1 retenue : plus aucun des 19 messages du script non plus.
3. **AC3 (#1531)** : les deux pages emploient `common-previous`, `common-next`, `common-pagination-range` ; plus de `>Précédent<`, `>Suivant<` ni de ` sur {total}` en dur dans les deux fichiers.
4. **AC4 (#1779)** : plus de `>Non<` ni de `>Réinitialiser<` en dur dans `contacts/+page.svelte` ; titre d'onglet traduit (Q3) ; `EndToEndId` et `Kesh` restent, motif écrit au commentaire de clôture de l'issue.
5. **AC5 (#2206, sous sa condition)** : `grep -rnw "UBS" crates/kesh-i18n/locales frontend/src/lib/features/bank-import/BankProfileForm.svelte` ne rend plus rien ; les trois aides disent les textes du § 3 dans les quatre locales et les replis.
6. **AC6 (#1092, #1128, #1451)** : `grep -n "pour les deux" frontend/src/lib/features/reconciliation/already-booked.ts`, `grep -n "veille de \`todayLocal\`" frontend/src/lib/shared/utils/local-date-guard.test.ts` et `grep -rn "aucune modale n" frontend/src/lib/features/reconciliation/GroupSettlementModal.*` ne rendent plus rien ; les nouveaux commentaires disent ce que fait le code (relu en revue). *Un commentaire ne se prouve pas par un test : un test qui lirait le texte du commentaire serait vrai par construction ; la preuve est le `grep` du symptôme et la relecture.*
7. **AC7** : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (valeur `5736` à `:1893` sur la tête de la fiche) **relevé par la garde**, jamais calculé à la main ; `npm run lint-i18n-ownership` vert ; parité des quatre locales verte (`kesh-i18n`, `parity_between_locales`, `loader.rs:880`).

## Tests (tests d'abord : chacun rouge sur la tête `12fb3148e`)

- **Garde de source** `frontend/src/lib/features/bank-import/libelles-114-4-i18n.test.ts` (patron : `lib/features/invoices/ecrans-facture-i18n.test.ts`, environnement `node`) : pour chacun des trois fichiers, la **liste fermée** des textes des §§ 1-2 cherchée comme **texte de balise** (`>\s*texte\s*<`) et, pour les attributs, comme chaîne (`aria-label="Modifier {`, `'Création…' : 'Créer'`…), commentaires retirés : rouge aujourd'hui (les textes y sont), vert après. Même fichier : les clés neuves existent dans les quatre catalogues (`catalogueDe`) et leur repli est la valeur fr-CH (`releveDesReplis`). Angle mort écrit en tête du test : une chaîne hors de la liste n'est pas couverte (la garde `i18n-libelle-en-dur.test.ts` ne voit pas les nœuds de texte, son en-tête le dit).
- **Rendu réel en en-CH** du formulaire de profil (un `describe` de plus dans le même fichier, ou `BankProfileForm.test.ts` **sans** le mock d'`i18nMsg` de `:17-18`, avec le dictionnaire relevé du catalogue en-CH, patron `contacts/contacts-i18n-realpath.test.ts`) : le libellé de `col-amount-input` est `amount`, celui de `col-date-input` `date`, l'option vide de l'encodage `— Auto-detect —`. Rouge aujourd'hui (`montant`).
- **#2206** : dans la garde de source, aucune valeur des trois clés ne contient `UBS` dans les quatre catalogues, ni les replis du fichier. Rouge aujourd'hui (12 lignes, 3 replis).
- **Mutation à jouer et consigner** au Dev Agent Record : remettre `<label for="col-amount-input">montant</label>` → la garde de source et le rendu en-CH rougissent ; restaurer puis `touch` le fichier (mémoire « mutation restaurée, binaire périmé »).
- Commentaires (#1092, #1128, #1451) : pas de test (AC6).
- Les tests existants qui moquent `i18nMsg` (`BankProfileForm.test.ts`, `users-page.test.ts`, `contacts-page.test.ts`) rendent le repli français, inchangé : ils doivent rester verts sans retouche ; s'ils rougissent, c'est un repli mal recopié.

## Tâches

1. [ ] **Étape 0** : `git merge origin/epic/114-nettoyage` ; relire chaque ligne citée (les numéros ont pu bouger) ; rejouer le `grep -rlw UBS` de la condition de #2206 ; lire la réponse de Guy à Q1, Q2, Q3 (sans réponse : Q1 hors fiche, Q2 texte seul, Q3 recommandation).
2. [ ] Garde de source et test de rendu **d'abord**, vus rouges (sortie consignée).
3. [ ] § 1 : dix clés (quatre locales) et sites de `BankProfileForm.svelte`.
4. [ ] § 3 (#2206) : trois valeurs dans les quatre locales et trois replis.
5. [ ] § 2 : page Utilisateurs (et script si Q1), page Carnet d'adresses, pagination.
6. [ ] § 4 : trois commentaires.
7. [ ] `sitesTotal` relevé par la garde (`i18n-keys.test.ts`), avec une ligne d'historique au patron des précédentes. **Le compteur est partagé avec les 114-3, 114-5 (si #1170) et 114-6** : la story écrit sa propre valeur ; la fusion dans l'epic le recompte depuis la source (CLAUDE.md § *Fusions et fichiers communs*).
8. [ ] **Grep du symptôme sur tout le dépôt** (valeur, pas formulation), sites traités ou motivés au Dev Agent Record : `>Non<`, `>Précédent<`, `>Suivant<`, ` sur {total}`, `>montant<`, `point-virgule`, `Auto-détection`, `\bUBS\b` dans `crates/kesh-i18n/locales` et les replis, `aucune modale n`, `veille de \`todayLocal\``, `pour les deux`. Les sites hors des fichiers de la story (autres pages qui écriraient `Précédent` en dur) se listent pour l'orchestrateur, sans être touchés.
9. [ ] **Manuel** (`docs/manual/fr/`) : aucune règle visible ne change (les valeurs fr-CH restent celles d'aujourd'hui ; les aides de #2206 ne sont pas citées au manuel, qui donne déjà l'exemple sans nom). La tâche est une **vérification** : `grep` des libellés touchés dans `docs/manual/fr` (`Nouvel utilisateur` est à `premier-demarrage.tex:462`, inchangé) et du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; ni `.tex` ni PDF ne changent, sauf si la vérification trouve un écart (alors le `.tex` seul, PDF régénérés à la release). Aucun document pour l'utilisateur ne nomme un epic.
10. [ ] Recette visuelle, puis gates.

## Gates

- **Frontend** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` (sous `scripts/mem-guard.sh`).
- **Rust ciblé** (catalogues compilés dans le serveur) : `cargo nextest run -p kesh-i18n` (parité des locales) et `cargo nextest run -E 'binary(textes_coherents)'` (les catalogues sont lus par ses gardes, G26 comprise : aucun texte neuf ne doit nommer un tiers) ; `cargo fmt --all -- --check` et `clippy` si un fichier Rust change (attendu : aucun).
- **Gate complet** avant le push final et la clôture (CLAUDE.md § *Test Locally First*), base remise à zéro.
- **E2E complet** au dernier commit de code (montage de `docs/testing.md`, `LANG=fr_CH.UTF-8` installée) : specs qui citent les textes en français (`bank-csv-import.spec.ts`, specs des utilisateurs et des contacts) inchangées puisque fr-CH ne change pas, sauf la plage de la page Contacts (« - » → « – ») : `grep -rn "sur [0-9]" frontend/tests/e2e` avant.

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e114/114-4/`, thème clair, base de démonstration)

Contrôles visibles touchés, **en fr-CH et en en-CH (ou de-CH)** : le formulaire de profil bancaire (séparateurs, encodage, mode colonne unique et mode débit/crédit, aides sans nom de banque) ; la page *Utilisateurs* (liste, badge « Vous », pagination si plus de 50 comptes sur la base de recette, sinon capture du composant seul) et ses **quatre dialogues** ; la page *Carnet d'adresses* (filtres Client/Fournisseur ouverts, bouton *Réinitialiser*, pagination, titre d'onglet). Jointes au Dev Agent Record et au prompt de la revue de code.

## Notes de version

- Le formulaire de profil bancaire CSV, la page *Utilisateurs* et la page *Carnet d'adresses* sont entièrement traduits en allemand, en italien et en anglais (libellés des colonnes, séparateurs, dialogues, filtres, pagination).
- Les aides du profil bancaire CSV ne citent plus de banque ; l'exemple du nombre de lignes à ignorer est celui du manuel.
- Sans migration.

## Fichiers touchés (dans ceux que le fichier d'epic déclare pour la 114-4)

- `frontend/src/lib/features/bank-import/BankProfileForm.svelte`
- `frontend/src/routes/(app)/users/+page.svelte`
- `frontend/src/routes/(app)/contacts/+page.svelte`
- `frontend/src/lib/features/reconciliation/already-booked.ts`
- `frontend/src/lib/shared/utils/local-date-guard.test.ts`
- `frontend/src/lib/features/reconciliation/GroupSettlementModal.svelte` et **son test** `GroupSettlementModal.test.ts` (commentaire `:1263-1264` de #1451 : le fichier d'epic ne nomme que le composant ; même module, aucune autre story ne le nomme)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` — **partagés** avec 114-3, 114-6 et 114-5 (si #1170) : les clés de la story vont **dans un bloc à elle**, près des clés de leur domaine (`bank-import-profile-labels-*` après `:1859` fr-CH, `users-*` après `:3082`, `contact-filter-*` après `:667`) ; un conflit se résout en gardant les deux côtés.
- `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`, **partagé**, recompté à chaque fusion)
- Tests neufs : `frontend/src/lib/features/bank-import/libelles-114-4-i18n.test.ts` (et, s'il porte le rendu en-CH, `BankProfileForm.test.ts`).
- **Pas touchés** : `crates/kesh-api/tests/textes_coherents.rs` (condition de #2206 non remplie, Q2) ; aucun `.tex`, aucun PDF, ni CHANGELOG ni `sprint-status.yaml`.

**Recoupements** : la branche `epic/72-comptes-clients` (epic ouvert) montre un diff sur `contacts/+page.svelte` contre sa base commune, mais ce diff est déjà dans `main` par squash (ex. `isClientLocked`, présent ici à `:1411`, publié en v0.28.0) : aucun recoupement réel établi ; à recontrôler à l'étape 0 (`git diff origin/main...origin/epic/72-comptes-clients -- <fichier>` contre le contenu actuel). Aucune autre branche ouverte ne touche les fichiers de la story (contrôlé ce jour contre `epic/113-securite`, `epic/70-factures-recurrentes`, `epic/80-baux-loyers`). *Règle de splitting* : cinq domaines du frontend (bank-import, users, contacts, reconciliation, shared), dont le code de production ne change que par des libellés et des commentaires (`shared` : un fichier de test seulement, qui ne compte pas comme module) : quatre modules de production au sens de CLAUDE.md, sous le seuil.

## Angles morts assumés

- La garde de source est une liste fermée : un texte en dur ajouté ailleurs n'est pas vu (la garde générale ne lit pas les nœuds de texte, choix chiffré de la 23-3b).
- Q1 non retenue : les 19 messages du script de la page Utilisateurs restent en français, tracés par une issue.
- #2206 : un nom de trois lettres n'est pas vu par G26 (Q2).

## Change Log

- 2026-12-24 : fiche rédigée (Opus 5.5), aucune passe de validation encore. 9 issues retenues (8 fermes, 1 conditionnelle), aucune sortie ; recomptes : #1777 48 textes de balisage (9 dans l'issue), #1779 4 sites (2 dans l'issue), #2206 quatre locales (trois dans l'issue), #2210 prémisse de l'avis partiellement inexacte.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
