# Story 114-4 : libellés en dur et commentaires du frontend (9 issues : 8 fermes, 1 conditionnelle)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5), workflow `bmad-create-story` sans interaction, code lu dans le worktree `kesh-114-4` (branche `story/114-4-libelles-en-dur`, partie de `origin/epic/114-nettoyage`, tête `12fb3148e`, kickoff de l'epic). Sources : fichier d'epic `_bmad-output/planning-artifacts/epic-114-nettoyage.md` § 114-4 ; notes de tri `kesh-gate-logs/e114/verif-D.md` ; les neuf issues relues par `gh issue view` (lecture seule) ; chaque prémisse cherchée au code. **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : textes (quatre locales), commentaires ; **aucune règle métier, aucune migration, aucun changement du contrat de l'API**. Release visée : v0.29.1.*

## Story

En tant qu'utilisateur de Kesh qui travaille en allemand, en italien ou en anglais,
je veux que le formulaire de profil bancaire et la page *Carnet d'adresses* soient entièrement traduits, ainsi que les libellés de la page *Utilisateurs* (ses messages construits en script aussi, si Q1 est retenue), et que les aides du profil CSV ne citent aucune banque,
afin de lire chaque écran dans la langue de l'installation, sans mot français égaré ni nom d'entreprise.

En tant que développeur, je veux que trois commentaires périmés (`already-booked.ts`, `local-date-guard.test.ts`, `GroupSettlementModal`) disent ce que fait le code.

## Questions au Project Lead (ouvertes ; la fiche ne tranche pas)

- **Q1 — #1777, messages construits en script de la page Utilisateurs.** L'issue (découpée de #339, « libellés français en dur dans le balisage ») liste le balisage. La page porte aussi **19 sites de messages en dur dans le script**, soit **12 messages distincts** (validation, toasts, erreurs : `routes/(app)/users/+page.svelte:145, 148, 151, 171, 177, 182, 204, 218, 224, 226, 228, 233, 251, 257, 259, 264, 283, 299, 306`, relevés au `grep` et relus ce jour). Le précédent de la 112-5a les a tracés à part (#2202 pour les factures) ; aucune issue ouverte ne les couvre (recherche faite en passe 1). **Recommandation : les inclure dans cette story** (même fichier, même domaine de clés `users-*`, mêmes gates ; la page devient entièrement traduite et aucune issue de plus ne s'ouvre). Le contenu de cette branche est **spécifié dès maintenant au § 2-bis**, pour être couvert par la validation. **Si Q1 est refusée** : le § 2-bis sort de la fiche et l'orchestrateur ouvre une issue « Page Utilisateurs : messages construits en script en français » (P4). La question reste ouverte jusqu'à la réponse de Guy ; la tâche 5b est **en attente de Q1**.
- **Q2 — #2206, la garde des noms de trois lettres.** La condition du kickoff est **non remplie au code** (§ 3) : la garde G26 ne voit pas « UBS » faute de plancher, mais l'abaisser à trois lettres avec l'empreinte de ce nom ferait rougir **128 fichiers versionnés** (`git grep -lw UBS` hors des trois exclusions de G26, `textes_coherents.rs:4132-4136` ; 169 sans exclusion) — manuels, tests Vitest, specs E2E, commentaires, et un écran visible hors des aides, `routes/design-system/+page.svelte:28` (« Banque UBS ») —, tous hors des fichiers de la story. Et il faut d'abord savoir si un **nom de banque cité en exemple** tombe sous la règle (G26 : « pour le comparer ou le juger »). **Recommandation** : corriger ici les **seules aides** (quatre locales et replis), qui n'ont besoin d'aucun nom (le manuel donne déjà l'exemple sans nom, `import-bancaire.tex:125-160`) ; l'issue demande aussi la garde : cette part ne doit pas disparaître dans une seule ligne de Change Log. Deux formes, à l'arbitrage de Guy : (a) **#2206 fermée sur les textes et une issue neuve pour la garde des noms de trois lettres** (recommandée : une issue ne se résout pas par morceaux sur deux releases) ; (b) #2206 laissée ouverte et recadrée sur la garde. Si Guy veut « UBS » banni de partout, la même issue neuve porte une story propre (128 fichiers, `design-system` compris). La question reste ouverte jusqu'à sa réponse ; la **clôture** de #2206 est **en attente de Q2** (la correction des aides, elle, suit la condition du kickoff et ne dépend pas de Q2).
- **Q3 — titre d'onglet de la page Contacts.** `contacts/+page.svelte:1032` écrit `Contacts — Kesh` ; le `h1` et le menu disent « Carnet d'adresses » (`contacts-page-title`, `nav-contacts`). Treize pages réemploient déjà la clé de leur titre dans `<title>` (`reconciliation/+page.svelte:55`, `credit-notes`, `open-items`…) : la recommandation est la convention du code. **Conséquences** : en français aussi, l'onglet passe de « Contacts — Kesh » à « Carnet d'adresses — Kesh » (à dire aux notes de version) ; et la spec E2E `frontend/tests/e2e/company-name-header.spec.ts:61` attend un titre qui contient `Contacts` pour `/contacts` (regex `.*Contacts.*`, insensible à la casse) : elle rougirait et se retouche (`['/contacts', "Carnet d'adresses"]`, fichier de test admis). Le manuel ne cite pas ce titre ; `tab-title.test.ts` n'emploie « Contacts — Kesh » que comme chaîne d'exemple. **Recommandation** : réemployer `contacts-page-title`, avec la retouche de la spec ; sinon une clé neuve `contacts-tab-title = Contacts` (et `Kontakte`, `Contatti`, `Contacts`), sans changement en français ni retouche de spec. La question reste ouverte jusqu'à la réponse de Guy ; le site `:1032` est **en attente de Q3**.

## Ce qui se lit au code (tête `12fb3148e`)

| Issue | Prio | Constat relu au code | Décision |
|---|---|---|---|
| **#1776** | P4 | Vrai, **recompté** : `lib/features/bank-import/BankProfileForm.svelte` porte **11** textes en dur : 10 dans le balisage, `:221` `; (point-virgule)`, `:222` `, (virgule)`, `:223` `\t (tabulation)`, `:251` `— Auto-détection —`, `:327` `date`, `:342` `débit`, `:356` `crédit`, `:371` `montant`, `:386` `référence`, `:390` `détails` ; et 1 en script, `:152` `errorMessage = 'Erreur inattendue.';` (affiché sous le formulaire quand l'envoi échoue hors `ApiError`). `UTF-8` et `ISO-8859-1` (`:252-253`) sont des noms de jeux de caractères : restent. Les numéros de l'issue (`:185…:309`) sont décalés. | **ferme** (§ 1) |
| **#2210** | P4 | Vrai pour les quatre légendes (`:327, :342, :356, :371`, sous-ensemble de #1776). **Prémisse partielle inexacte** : l'avis d'erreur (`avisChamp`, `:160-166`) n'affiche que `bank-import-profile-errors-integer-required` (`:100-103`), **sans reprendre la légende** ; le mélange des langues n'existe que pour un lecteur d'écran (nom accessible `montant` + description `Geben Sie eine ganze Zahl ein.` reliée par `aria-describedby`). Le remède (quatre clés de légende) reste juste. | **ferme**, traitée avec #1776 |
| **#1777** | P4 | Vrai, **recompté** : `routes/(app)/users/+page.svelte` n'a que quatre appels `i18nMsg` (`:31`, `:38`, `:113`, `:357` ; la cinquième ligne du `grep`, `:19`, est l'import) ; **48 textes en dur dans le balisage** (§ 2), au lieu des 9 que l'issue liste (`:297…:504`, décalés). La 113-3 ne touche pas ce fichier (vérifié au kickoff). | **ferme** (§ 2 ; script sous Q1) |
| **#1531** | P4 | Réduit, vrai : `contacts/+page.svelte:1268-1269` et `users/+page.svelte:421-422` écrivent `Précédent` / `Suivant` ; **la plage voisine aussi** (`contacts:1265` `{pageStart}-{pageEnd} sur {total}`, `users:419` `… sur {total}`). La liste des factures emploie le composant `Pagination` (commentaire de l'issue). Les clés `common-previous`, `common-next`, `common-pagination-range` existent dans les quatre catalogues (`fr-CH/messages.ftl:1258-1261`, autres `:1181-1184`). | **ferme** (§ 2, variante simple : clés seules) |
| **#1779** | P4 | Réduit, vrai : `contacts/+page.svelte:1110` et `:1124` `<option value="false">Non</option>` (les « Oui » voisins passent par `contact-form-is-client`/`-supplier`). **Recompte** : deux sites de plus sur la même page, hors de l'issue : `:1032` `<title>Contacts — Kesh</title>` (Q3) et `:1138` bouton `Réinitialiser`. Écartés, avec motif : `payment-batches/[id]/+page.svelte` `EndToEndId` (terme de la norme ISO 20022, identique dans toutes les langues) et `login/+page.svelte` `Kesh` (nom propre). | **ferme** (§ 2) |
| **#1092** | P4 | Vrai : `lib/features/reconciliation/already-booked.ts:8-10` « Une seule condition pour les deux : une ligne » (ligne coupée court) ; « les deux » ne désigne plus rien de net (lecture plausible : *le texte* et *la condition* de la phrase précédente). **Et l'énumération `:7-8` est incomplète** : elle nomme quatre gestes (*Accepter*, *Écriture manuelle*, *Éclater*, *Rejeter*) alors que **cinq** passent par la garde — type `GuardedGesture` à cinq variantes (`ReconciliationProposals.svelte:553-558`, dont `group`), appel `:671` `guard({ kind: 'group', … })`, et l'en-tête du parent (`:548-551`) nomme *Régler des factures…* (Story 43-3, #823, D1). Le reste de l'en-tête (le geste hors garde *Rattacher*, `:11-13`) est juste. | **ferme** (§ 4) |
| **#1128** | P4 | Vrai : `lib/shared/utils/local-date-guard.test.ts:96-97` dit que la borne du verrou « prend la veille de `todayLocal` » ; le code prend `dayBefore(todayInZurich())` (`routes/(app)/settings/+page.svelte:839` et `:841`). Le chemin de l'issue (`lib/shared/`) est faux, la ligne aussi. Le décompte « sept entrées » (`:95`) est juste : `ALLOWLIST` (`:99`) a 7 entrées (recompté). | **ferme** (§ 4) |
| **#1451** | P4 | Vrai : « le parent relit … dès qu'aucune modale n'est ouverte » à `GroupSettlementModal.svelte:109` et `:916-918`, et `GroupSettlementModal.test.ts:1263-1264` ; le parent attend en fait `reloadMustWait()` = `anyModalOpen() \|\| busy` (`ReconciliationProposals.svelte:510-513`), et la fin d'un lot ne relit pas (`:532-543`, « jamais à la fin d'un lot »). Lignes de l'issue (`:91, :671, :1137`) décalées. | **ferme** (§ 4) |
| **#2206** | P4 | Vrai, et **en-CH aussi** (l'issue dit trois locales) : « UBS » dans `bank-import-profile-labels-header-row-count-help`, `-debit-sign-negative`, `-col-currency-help` : `fr-CH/messages.ftl:1845, 1848, 1852` ; `de-CH`, `it-CH`, `en-CH` `:1756, 1759, 1763` ; replis `BankProfileForm.svelte:276, 319, 408`. G26 : `LONGUEUR_MIN_D_UN_NOM = 4` (`crates/kesh-api/tests/textes_coherents.rs:4145`) ; l'empreinte de `ubs` n'est pas dans `EMPREINTES_DE_TIERS` (`:4110`, 19 entrées ; SHA-256 calculé ce jour, absent). | **conditionnelle** (§ 3, Q2) |

**Sorties** : aucune. Les neuf issues se vérifient au code ; aucune ne demande de règle métier, de migration ni de changement d'API (liste « stories de correction » vide).

## § 1 — #1776 et #2210 : `BankProfileForm.svelte`

Onze textes : **dix clés neuves**, domaine `bank-import-profile-labels-*` (le fichier vit sous `lib/features/bank-import/` : `lint-i18n-ownership` impose ce préfixe), et **un réemploi**, la clé commune `error-unexpected` pour `:152`. **La valeur fr-CH reprend le texte actuel à l'identique** : le manuel (`import-bancaire.tex:231, 254`, « date, montant, débit, crédit », « référence, détails ») et les E2E en français ne changent pas.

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
| `:152` (script) | `error-unexpected` (**existante**, aucune clé neuve) | `Erreur inattendue.` (fr-CH `:3146`) | `Unerwarteter Fehler.` | `Errore imprevisto.` | `Unexpected error.` |

Points d'exécution :

- **`\t`** : en Fluent, la barre oblique inverse d'un texte est littérale (`\t (tabulation)` s'affiche tel quel, comme aujourd'hui) ; dans le repli JavaScript, l'écrire `'\\t (tabulation)'`, sinon le repli porte une vraie tabulation et diverge du catalogue (garde de parité des replis).
- Vocabulaire allemand et italien : celui du catalogue voisin, « Soll/Haben » (`de-CH:1757, 1761`) et « Dare/Avere » (`it-CH:1757, 1761`), en minuscules comme les autres légendes de la locale (`valuta (facoltativa)`).
- `:152` : `errorMessage = i18nMsg('error-unexpected', 'Erreur inattendue.');`, comme `BankImportUpload.svelte:189` et `ManualStatementForm.svelte:402`, qui réemploient déjà cette clé.
- L'avis d'erreur ne change pas (`:100-103`) : il ne reprend pas la légende (constat de #2210). Le nom accessible du champ devient traduit par la légende, ce qui règle le mélange vu par un lecteur d'écran.

## § 2 — #1777, #1531, #1779 : pages Utilisateurs et Carnet d'adresses

Ces deux fichiers sont sous `routes/` : `lint-i18n-ownership` ne les contrôle pas ; on garde quand même les préfixes de leur page (`users-*`, `contact-*`/`contacts-*`) et les clés `common-*` existantes. Valeur fr-CH = texte actuel, sauf deux changements visibles en français : la plage (« – » au lieu de « - » à la page Contacts, typographie du composant `Pagination`) et, si la recommandation de Q3 est retenue, le titre d'onglet de la page Contacts (« Carnet d'adresses — Kesh » au lieu de « Contacts — Kesh »).

**Ternaires** (`:475`, `:518`, `:539`, `:569`) : **deux appels littéraux**, jamais un ternaire en premier argument — `{createSubmitting ? i18nMsg('common-creating', 'Création…') : i18nMsg('common-create', 'Créer')}`. Un ternaire dans la clé crée un site « gabarit » (`MOTIFS_DYNAMIQUES`, `ATTENDU.sitesGabarit` d'`i18n-keys.test.ts`) qui échappe au relevé des replis.

**Allemand, italien, anglais** : le vocabulaire suit les clés existantes qui disent la même chose, à reprendre telles quelles — `setup-username-label` (`Benutzername` / `Nome utente` / `Username`), `setup-password-label` (`Passwort` / `Password` / `Password`), `setup-password-confirm-label` (`Passwort bestätigen` / `Conferma password` / `Confirm password`), `auth-recovery-new-password-label` (`Neues Passwort` / `Nuova password` / `New password`), `nav-users` (`Benutzer` / `Utenti` / `Users`) ; les valeurs de-CH, it-CH et en-CH des autres clés neuves s'écrivent au développement dans ce vocabulaire et se relisent en revue.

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
| `:475` | `'Création…' : 'Créer'` | `common-creating`, `common-create` (deux appels littéraux) |
| `:486` | `Modifier « {editUser?.username} »` | **neuve** `users-edit-title` (`{ $username }`) |
| `:487` | `Modifiez le rôle ou le statut de cet utilisateur.` | **neuve** `users-edit-description` |
| `:511` | `Compte actif` | **neuve** `users-active-account` |
| `:518` | `'Enregistrement…' : 'Enregistrer'` | `common-saving`, `common-save` (deux appels littéraux) |
| `:529` | `Désactiver « {…} » ?` | **neuve** `users-disable-title` |
| `:531` | `Cette action désactivera le compte. …` | **neuve** `users-disable-description` |
| `:539` | `'Désactivation…' : 'Désactiver'` | **neuves** `users-disabling`, `users-disable-submit` (deux appels littéraux) |
| `:549` | `Réinitialiser le mot de passe de « {…} »` | **neuve** `users-reset-title` |
| `:550` | `Définissez un nouveau mot de passe pour cet utilisateur.` | **neuve** `users-reset-description` |
| `:554` | `Nouveau mot de passe` | **neuve** `users-new-password` |
| `:569` | `'Réinitialisation…' : 'Réinitialiser'` | **neuves** `users-resetting`, `users-reset-submit` (deux appels littéraux) |
| `:419` (#1531) | `{offset + 1}–{…} sur {total}` | `common-pagination-range` (`from`, `to`, `total`) |
| `:421`, `:422` (#1531) | `Précédent`, `Suivant` | `common-previous`, `common-next` |

Décompte (périmètre : textes du balisage de `users/+page.svelte`, chaque branche d'un ternaire comptée) : 48 pour #1777 (vérification : 17 hors dialogues dont la plage, moins la plage = 16 ; dialogues 11 + 9 + 5 + 7 = 32) et 3 pour #1531. **31 clés neuves `users-*`** (recomptées ligne à ligne sur la table, de `users-page-title` à `users-reset-submit`), à recompter au développement. Avec les 10 du § 1 et les 2 `contact-filter-*`, la story ajoute **43 clés neuves** hors Q1 et Q3 (Q1 : 11 de plus, § 2-bis ; Q3 refusée : 1 de plus, `contacts-tab-title`). Le libellé des rôles passe déjà par `userRoleLabel` (`shared/utils/role-label.ts`) : rien à faire. Les deux entrées de `ALLOWLIST_INSTANTS` de `local-date-guard.test.ts` qui nomment ce fichier (fragments `` `new Date(iso)` le `` et `if (isNaN(new Date(iso).getTime())) return '—';`) ne doivent pas être touchées : ne pas modifier `formatDate`.

**Page Carnet d'adresses (#1779 : 4 ; #1531 : 3)**, `routes/(app)/contacts/+page.svelte` :

| Lignes | Texte | Clé |
|---|---|---|
| `:1110`, `:1124` (#1779) | `Non` (options des filtres Client et Fournisseur) | **neuve** `contact-filter-no` (`Nein`, `No`, `No`) |
| `:1138` (#1779, recompte) | `Réinitialiser` | **neuve** `contact-filter-reset` (patron : `journal-entries-filter-reset`) |
| `:1032` (#1779, recompte) | `Contacts — Kesh` | **en attente de Q3** : `contacts-page-title` (recommandé) ou neuve `contacts-tab-title` |
| `:1265` (#1531) | `{pageStart}-{pageEnd} sur {total}` | `common-pagination-range` |
| `:1268`, `:1269` (#1531) | `Précédent`, `Suivant` | `common-previous`, `common-next` |

**Italien** : registre « voi » pour les phrases neuves qui s'adressent à l'utilisateur (`Create un nuovo account utente.`, `Definite una nuova password…`, `Modificate il ruolo…`). C'est la décision du Project Lead du 2026-11-28 pour les **refus**, étendue ici par cohérence aux consignes neuves ; elle n'est pas une « règle de la 58-4 » : l'harmonisation (#874) est sortie de la 58-4 (`58-4-textes-interface-i18n.md:29`, `:145`), et le catalogue it-CH reste mêlé (le voisin `bank-import-profile-labels-filename-pattern-help`, it-CH `:1749`, est au « tu »). La story ne touche pas les clés voisines.

## § 2-bis — Messages du script de la page Utilisateurs (**en attente de Q1** ; sort de la fiche si Q1 est refusée)

12 messages distincts sur 19 sites, `routes/(app)/users/+page.svelte`, relus ce jour. Un réemploi (`error-unexpected`, clé commune, comme au § 1) et **11 clés neuves** `users-*`, dont les valeurs de-CH, it-CH et en-CH reprennent le vocabulaire des clés de référence citées (même sens, autre domaine : `routes/` n'est pas contrôlé par `lint-i18n-ownership`, mais la clé de la page garde son préfixe). Valeur fr-CH = texte actuel. Les toasts portent `{ $username }` (troisième argument d'`i18nMsg`, comme `users-password-too-short` à `:31-35`).

| Sites | Texte actuel | Clé | Arguments | Référence de vocabulaire |
|---|---|---|---|---|
| `:145` | `Le nom d'utilisateur est requis.` | **neuve** `users-username-required` | — | `setup-username-label` |
| `:148`, `:283` | `Les mots de passe ne correspondent pas.` | **neuve** `users-password-mismatch` | — | `setup-password-mismatch` (`Die Passwörter stimmen nicht überein.` / `Le password non corrispondono.` / `Passwords do not match.`) |
| `:151`, `:204` | `Format d'email invalide.` | **neuve** `users-email-invalid` | — | `setup-email-invalid` (`Ungültiges E-Mail-Format.` / `Formato email non valido.` / `Invalid email format.`) |
| `:171` | `` `Utilisateur « ${…} » créé.` `` | **neuve** `users-toast-created` | `username` | — |
| `:177` | `Ce nom d'utilisateur est déjà pris.` | **neuve** `users-username-taken` | — | `setup-username-label` |
| `:182`, `:233`, `:264`, `:306` | `Erreur inattendue.` | `error-unexpected` (**existante**) | — | — |
| `:218` | `` `Utilisateur « ${…} » modifié.` `` | **neuve** `users-toast-updated` | `username` | — |
| `:224` | `Les données ont été modifiées. Rechargez la page.` | **neuve** `users-conflict-reload` | — | — |
| `:226`, `:257` | `Vous ne pouvez pas désactiver votre propre compte.` | **neuve** `users-cannot-disable-self` | — | — |
| `:228`, `:259` | `Impossible de désactiver le dernier administrateur.` | **neuve** `users-cannot-disable-last-admin` | — | `error-cannot-disable-last-admin` (sans point final : valeur fr-CH **non** réemployée, elle diverge du texte affiché) |
| `:251` | `` `Utilisateur « ${…} » désactivé.` `` | **neuve** `users-toast-disabled` | `username` | — |
| `:299` | `` `Mot de passe de « ${…} » réinitialisé.` `` | **neuve** `users-toast-password-reset` | `username` | `setup-password-label` |

Décompte (périmètre : script de `users/+page.svelte`, `:120-310`) : 19 sites = 1 + 2 + 2 + 1 + 1 + 4 + 1 + 1 + 2 + 2 + 1 + 1 ; 12 messages ; 11 clés neuves + 1 réemploi. Les deux `toast.error(err.message)` et `createError = err.message` affichent le message du serveur : hors périmètre. Aucune collision avec les clés existantes (`users-password-too-short`, `-blank`, `-load-error`, `-retry`) ni avec celles du § 2 (`users-status-disabled` ≠ `users-toast-disabled`).

**Garde de source** : les 12 textes s'ajoutent à la liste fermée, cherchés comme **chaînes de script** (`'Les mots de passe ne correspondent pas.'`, `` `Utilisateur « ${ `` …), commentaires retirés.

**Tests qui lisent ces messages** : `frontend/tests/e2e/users.spec.ts:112` (`ne correspondent pas`, fr-CH inchangé : vert) ; aucun test unitaire de `routes/(app)/users/` ne lit l'un de ces textes (`grep` fait ce jour ; `users-password-length-page.test.ts` lit les messages de longueur, déjà traduits). Les moques de `svelte-sonner` (`toast.success`/`toast.error` en `vi.fn()`) ne vérifient pas le texte.

## § 3 — #2206 (conditionnelle) : les aides du profil CSV

**Condition du kickoff** : « abaisser le plancher `LONGUEUR_MIN_D_UN_NOM` de `textes_coherents.rs` sans faux positif, sinon la seule correction des catalogues ». **État au code ce jour** : l'empreinte de `ubs` n'est pas dans la liste ; l'y mettre avec un plancher à 3 rendrait **128 fichiers** en faute (périmètre de G26 : `git grep -lw UBS -- . ':(exclude)_bmad-output/implementation-artifacts/' ':(exclude)_bmad/' ':(exclude).claude/'` = 128 ; 169 sans exclusion ; 123 si l'on exclut tout `_bmad-output`), dont les manuels (`plan-comptable.tex:59`, `comptes-bancaires.tex:21`, `mise-a-jour-de-kesh.tex:689, 725`) et des dizaines de tests : la condition **n'est pas remplie**. Étape 0 : rejouer ce `git grep` ; s'il rend toujours des fichiers hors des aides, **seule la correction des textes** se fait (condition du kickoff), et `textes_coherents.rs` n'est pas touché. Ce que devient la part « garde » de l'issue est **en attente de Q2**.

Textes neufs (quatre locales, replis identiques à `BankProfileForm.svelte:276, 319, 408`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `…-header-row-count-help` | `Ligne de titres comprise ; les lignes vides ne comptent pas. Exemple : huit lignes de présentation et la ligne de titres font 9.` | `Einschliesslich der Titelzeile; leere Zeilen zählen nicht. Beispiel: acht Vorspannzeilen und die Titelzeile ergeben 9.` | `Riga dei titoli compresa; le righe vuote non contano. Esempio: otto righe di presentazione e la riga dei titoli fanno 9.` | `Title line included; blank lines do not count. Example: eight preamble lines and the title line make 9.` |
| `…-debit-sign-negative` | `Débits écrits avec un signe moins (−500.00)` | `Belastungen mit Minuszeichen (−500.00)` | `Addebiti scritti con il segno meno (−500.00)` | `Debits written with a minus sign (−500.00)` |
| `…-col-currency-help` | `Colonne qui porte la devise de chaque ligne. Sans elle, le relevé est supposé en francs suisses (CHF).` | `Spalte mit der Währung jeder Zeile. Ohne sie wird der Auszug in Schweizer Franken (CHF) angenommen.` | `Colonna che riporta la valuta di ogni riga. Senza di essa, l’estratto è considerato in franchi svizzeri (CHF).` | `Column holding each line’s currency. Without it, the statement is assumed to be in Swiss francs (CHF).` |

L'exemple « huit lignes de présentation, 9 » est celui du manuel (`import-bancaire.tex:129, 160`), et le libellé du sens des débits y est déjà sans nom (`import-bancaire.tex` § *Régler le sens des montants*). Les commentaires de code qui nomment la banque (`bank-profile.types.ts:18`, `BankImportUpload.svelte:382`) ne s'affichent pas et sont hors des fichiers de la story : ils restent (Q2). **Hors lot, signalé** : `routes/design-system/+page.svelte:28` affiche « Banque UBS » dans une donnée d'exemple ; hors des fichiers de la story et des aides, il relève de Q2 (issue neuve de la garde).

## § 4 — #1092, #1128, #1451 : commentaires

- **#1092** (`already-booked.ts:8-10`) : remplacer « Une seule condition pour les deux : une ligne / est signalée si et seulement si elle porte un avertissement. » par **« Une seule condition pour tous ces gestes : une ligne est signalée si et seulement si elle porte un avertissement. »** (une ligne pleine, sans coupure, **sans nombre**). Et compléter l'énumération `:7-8` : « … avant *Accepter*, *Écriture manuelle*, *Éclater*, — depuis la Story 43-3 (#823) — *Régler des factures…* et — depuis la Story 35-4 (#1023) — *Rejeter*. » (les cinq variantes de `GuardedGesture`, `ReconciliationProposals.svelte:553-558`, et l'ordre de son en-tête `:548-551`).
- **#1128** (`local-date-guard.test.ts:96-97`) : « elle prend la veille de `todayLocal`, le serveur jugeant au jour de Zurich » → **« elle prend `dayBefore(todayInZurich())`, le serveur jugeant au jour de Zurich »**. Ne pas toucher `:10` (règle générale, juste) ni le décompte « sept entrées » (juste).
- **#1451** (`GroupSettlementModal.svelte:109`, `:916-918` ; `GroupSettlementModal.test.ts:1263-1264`) : reformuler comme `ReconciliationProposals.svelte:510-543` : **« le parent relit sa liste dès que rien ne retient la relecture — aucune modale ouverte, aucun lot *Accepter*/*Rejeter* en cours (`reloadMustWait()`) ; la fin d'un lot ne relit pas, le règlement attend la relecture suivante »**. Aucun changement de comportement. Trois sites à ce jour : `GroupSettlementModal.svelte:109`, `:916-917` (la phrase est coupée entre « quand aucune modale » et « n'est ouverte »), `GroupSettlementModal.test.ts:1263`. **Écarté d'avance** : `LinkSettlementModal.svelte:181` (« le parent relit sa liste si aucune modale n'est ouverte ») décrit un autre mécanisme — sa condition est l'état `open` de sa propre modale (`if (!open) onSuccess()`, `:183`), et `onLinkSuccess` relit sans condition (`ReconciliationProposals.svelte:453-459`) ; fichier hors de la story, non touché.

## Critères d'acceptation

1. **AC1 (#1776, #2210)** : `BankProfileForm.svelte` ne porte plus aucun des onze textes du § 1 (dix en texte de balise, `'Erreur inattendue.'` en script) ; les dix clés neuves existent dans les quatre catalogues, `:152` emploie `error-unexpected` ; repli = valeur fr-CH ; rendu en en-CH, les légendes des colonnes sont anglaises.
2. **AC2 (#1777)** : `users/+page.svelte` ne porte plus aucun des 48 textes du § 2 (balisage et `aria-label`) ; clés neuves dans les quatre catalogues, replis = fr-CH ; les ternaires passent par deux appels littéraux. **En attente de Q1** : si elle est retenue, plus aucun des 19 sites du script non plus (§ 2-bis : 11 clés neuves, `error-unexpected` réemployée).
3. **AC3 (#1531)** : les deux pages emploient `common-previous`, `common-next`, `common-pagination-range` ; plus de `>Précédent<`, `>Suivant<` ni de ` sur {total}` en dur dans les deux fichiers.
4. **AC4 (#1779)** : plus de `>Non<` ni de `>Réinitialiser<` en dur dans `contacts/+page.svelte` ; titre d'onglet traduit, **en attente de Q3** (clé selon la réponse ; si `contacts-page-title`, spec `company-name-header.spec.ts:61` retouchée) ; `EndToEndId` et `Kesh` restent, motif écrit au commentaire de clôture de l'issue.
5. **AC5 (#2206, sous sa condition)** : `grep -rnw "UBS" crates/kesh-i18n/locales frontend/src/lib/features/bank-import/BankProfileForm.svelte` ne rend plus rien ; les trois aides disent les textes du § 3 dans les quatre locales et les replis.
6. **AC6 (#1092, #1128, #1451)** : `grep -n "pour les deux" frontend/src/lib/features/reconciliation/already-booked.ts`, `grep -n "veille de \`todayLocal\`" frontend/src/lib/shared/utils/local-date-guard.test.ts` et `grep -rn "aucune modale" frontend/src/lib/features/reconciliation/GroupSettlementModal.*` ne rendent plus rien (ce dernier rend trois lignes aujourd'hui, `:109`, `:916` et test `:1263` ; l'ancien motif `aucune modale n` ne voyait pas `:916`, coupée en fin de ligne) ; l'énumération d'`already-booked.ts:7-8` nomme les cinq gestes ; les nouveaux commentaires disent ce que fait le code (relu en revue). *Un commentaire ne se prouve pas par un test : un test qui lirait le texte du commentaire serait vrai par construction ; la preuve est le `grep` du symptôme et la relecture.*
7. **AC7** : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (valeur `5736` à `:1893` sur la tête de la fiche) **relevé par la garde**, jamais calculé à la main ; `npm run lint-i18n-ownership` vert ; parité des quatre locales verte (`kesh-i18n`, `parity_between_locales`, `loader.rs:880`).

## Tests (tests d'abord : chacun rouge sur la tête `12fb3148e`)

- **Garde de source** `frontend/src/lib/features/bank-import/libelles-114-4-i18n.test.ts` (patron : `lib/features/invoices/ecrans-facture-i18n.test.ts`, environnement `node`) : pour chacun des trois fichiers, la **liste fermée** des textes des §§ 1-2 cherchée comme **texte de balise** (`>\s*texte\s*<`) et, pour les attributs et le script, comme chaîne (`aria-label="Modifier {`, `'Création…' : 'Créer'`, `errorMessage = 'Erreur inattendue.'`… ; et les 12 textes du § 2-bis si Q1 est retenue), commentaires retirés : rouge aujourd'hui (les textes y sont), vert après. Même fichier : les clés neuves existent dans les quatre catalogues (`catalogueDe`) et leur repli est la valeur fr-CH (`releveDesReplis`). **Comparaison sur la liste explicite des clés neuves**, non par préfixe : `ecartsAuCatalogue` (`i18n-repli-catalogue.ts:82`) juge par préfixe dans les deux sens et signalerait les autres clés `bank-import-profile-labels-*` (portées par `BankProfileList`, ou par le site en ternaire de `BankProfileForm.svelte:428`, non littéral) comme « demandées par aucun site littéral ». Angle mort écrit en tête du test : une chaîne hors de la liste n'est pas couverte (la garde `i18n-libelle-en-dur.test.ts` ne voit pas les nœuds de texte, son en-tête le dit).
- **Rendu réel en en-CH** du formulaire de profil (un `describe` de plus dans le même fichier, ou `BankProfileForm.test.ts` **sans** le mock d'`i18nMsg` de `:17-18`, avec le dictionnaire **lu dans le catalogue en-CH par `catalogueDe(…, 'en-CH')`**, jamais recopié à la main comme le fait `contacts/contacts-i18n-realpath.test.ts` : recopié, le test fournirait lui-même la valeur qu'il affirme) : le libellé de `col-amount-input` est `amount`, celui de `col-date-input` `date`, l'option vide de l'encodage `— Auto-detect —`. Rouge aujourd'hui (`montant`).
- **#2206** : dans la garde de source, aucune valeur des trois clés ne contient `UBS` dans les quatre catalogues, ni les replis du fichier. Rouge aujourd'hui (12 lignes, 3 replis).
- **Mutation à jouer et consigner** au Dev Agent Record : remettre `<label for="col-amount-input">montant</label>` → la garde de source et le rendu en-CH rougissent ; restaurer puis `touch` le fichier (mémoire « mutation restaurée, binaire périmé »).
- Commentaires (#1092, #1128, #1451) : pas de test (AC6).
- **Tests existants, inventaire des moques d'`i18nMsg`** (relu ce jour) :
  - repli brut (`(_key, fallback) => fallback`) : `BankProfileForm.test.ts:17-18`, `users-page-load-error.test.ts`, `contacts-page-load-error.test.ts`, `contacts-page-role.test.ts` ;
  - repli interpolé (arguments substitués comme le vrai) : `users-password-length-page.test.ts`, `contacts-page.test.ts`, `contacts-conflict-page.test.ts`, `contacts-layout-page.test.ts` ;
  - catalogue réel : `contacts-i18n-realpath.test.ts` ;
  - aucun moque (vrai `i18nMsg`, qui rend le repli faute de catalogue chargé) : `users-page.test.ts`, `users-dates-page.test.ts` ;
  - **par la clé** (`⟦clé⟧`, sans repli ni interpolation) : `routes/(app)/users/users-roles-page.test.ts:13`.

  Les quatre premières familles rendent le français d'aujourd'hui : elles restent vertes sans retouche (un rouge y signale un repli mal recopié). **`users-roles-page.test.ts` rougit** : dès que `aria-label="Modifier {user.username}"` (`users/+page.svelte:394`) passe par `i18nMsg('users-action-edit', …)`, le nom accessible des trois boutons *Modifier* devient `⟦users-action-edit⟧`, et `findByRole('button', { name: 'Modifier lecteur' })` (`:157`, `:182`) ne trouve plus rien. **Retouche prescrite** (fichier de test admis, § *Fichiers touchés*) : chercher le bouton dans sa ligne, `within(getByTestId('user-row-lecteur')).getByRole('button', { name: '⟦users-action-edit⟧' })` (le `data-testid` existe, `+page.svelte:374`) ; ne pas changer la moque, dont les autres assertions (`⟦layout-role-…⟧`) dépendent. Ce rouge est attendu et ne signale pas un repli mal recopié.

## Tâches

1. [ ] **Étape 0** : `git merge origin/epic/114-nettoyage` ; relire chaque ligne citée (les numéros ont pu bouger) ; rejouer le `git grep -lw UBS` de la condition de #2206 (périmètre de G26) ; lire la réponse de Guy à Q1, Q2, Q3. **Une question sans réponse reste ouverte** : les tâches qui en dépendent (5b pour Q1, le site `:1032` de la tâche 5a pour Q3, la clôture de #2206 pour Q2) restent **en attente**, le reste avance.
2. [ ] Garde de source et test de rendu **d'abord**, vus rouges (sortie consignée).
3. [ ] § 1 : dix clés neuves (quatre locales) et onze sites de `BankProfileForm.svelte` (`:152` par `error-unexpected`).
4. [ ] § 3 (#2206) : trois valeurs dans les quatre locales et trois replis. Clôture de #2206 et sort de la part « garde » : **en attente de Q2**.
5. [ ] a. § 2 : page Utilisateurs (balisage), page Carnet d'adresses, pagination ; titre d'onglet `:1032` **en attente de Q3** (et, si `contacts-page-title`, retouche de `company-name-header.spec.ts:61`) ; retouche de `users-roles-page.test.ts` (§ *Tests*).
   b. § 2-bis : messages du script de la page Utilisateurs, **en attente de Q1**.
6. [ ] § 4 : trois commentaires.
7. [ ] `sitesTotal` relevé par la garde (`i18n-keys.test.ts`), avec une ligne d'historique au patron des précédentes. **Le compteur est partagé avec les 114-3, 114-5 (si #1170) et 114-6** : la story écrit sa propre valeur ; la fusion dans l'epic le recompte depuis la source (CLAUDE.md § *Fusions et fichiers communs*).
8. [ ] **Grep du symptôme sur tout le dépôt** (valeur, pas formulation), sites traités ou motivés au Dev Agent Record : `>Non<`, `>Précédent<`, `>Suivant<`, ` sur {total}`, `>montant<`, `point-virgule`, `Auto-détection`, `Erreur inattendue` dans les trois fichiers de la story, `\bUBS\b` dans `crates/kesh-i18n/locales` et les replis, `aucune modale` (sans le `n`, qui manquait `:916`), `veille de \`todayLocal\``, `pour les deux`. Les sites hors des fichiers de la story (autres pages qui écriraient `Précédent` en dur) se listent pour l'orchestrateur, sans être touchés ; déjà connus et motivés : `LinkSettlementModal.svelte:181` (§ 4, autre mécanisme), `routes/design-system/+page.svelte:28` (§ 3, Q2), et les autres `'Erreur inattendue.'` en dur hors des trois fichiers, à lister.
9. [ ] **Manuel** (`docs/manual/fr/`) : aucune règle visible ne change (les valeurs fr-CH restent celles d'aujourd'hui ; les aides de #2206 ne sont pas citées au manuel, qui donne déjà l'exemple sans nom). La tâche est une **vérification** : `grep` des libellés touchés dans `docs/manual/fr` (`Nouvel utilisateur` est à `premier-demarrage.tex:462`, inchangé) et du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; ni `.tex` ni PDF ne changent, sauf si la vérification trouve un écart (alors le `.tex` seul, PDF régénérés à la release). Aucun document pour l'utilisateur ne nomme un epic.
10. [ ] Recette visuelle, puis gates.

## Gates

- **Frontend** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` (sous `scripts/mem-guard.sh`).
- **Rust ciblé** (catalogues compilés dans le serveur) : `cargo nextest run -p kesh-i18n` (parité des locales) et `cargo nextest run -E 'binary(textes_coherents)'` (les catalogues sont lus par ses gardes, G26 comprise : aucun texte neuf ne doit nommer un tiers) ; `cargo fmt --all -- --check` et `clippy` si un fichier Rust change (attendu : aucun).
- **Gate complet** avant le push final et la clôture (CLAUDE.md § *Test Locally First*), base remise à zéro.
- **E2E complet** au dernier commit de code (montage de `docs/testing.md`, `LANG=fr_CH.UTF-8` installée) : specs qui citent les textes en français (`bank-csv-import.spec.ts`, specs des utilisateurs et des contacts) inchangées puisque fr-CH ne change pas, sauf la plage de la page Contacts (« - » → « – ») : `grep -rn "sur [0-9]" frontend/tests/e2e` avant ; et, si Q3 retient `contacts-page-title`, le titre d'onglet lu par `company-name-header.spec.ts:61` (retouche prévue, § *Fichiers touchés*).

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e114/114-4/`, thème clair, base de démonstration)

Contrôles visibles touchés, **en fr-CH et en en-CH (ou de-CH)** : le formulaire de profil bancaire (séparateurs, encodage, mode colonne unique et mode débit/crédit, aides sans nom de banque) ; la page *Utilisateurs* (liste, badge « Vous », pagination si plus de 50 comptes sur la base de recette, sinon capture du composant seul) et ses **quatre dialogues** (avec un message de validation et un toast si Q1 est retenue) ; la page *Carnet d'adresses* (filtres Client/Fournisseur ouverts, bouton *Réinitialiser*, pagination, titre d'onglet). Jointes au Dev Agent Record et au prompt de la revue de code.

## Notes de version

- **Selon Q1** (une seule des deux lignes part) :
  - Q1 retenue : « Le formulaire de profil bancaire CSV, la page *Utilisateurs* et la page *Carnet d'adresses* sont entièrement traduits en allemand, en italien et en anglais (libellés des colonnes, séparateurs, dialogues, messages, filtres, pagination). »
  - Q1 refusée : « Le formulaire de profil bancaire CSV et la page *Carnet d'adresses* sont entièrement traduits en allemand, en italien et en anglais, ainsi que les libellés de la page *Utilisateurs* (colonnes, séparateurs, dialogues, filtres, pagination). » — jamais « entièrement » pour la page *Utilisateurs*, dont les messages restent en français.
- **Selon Q3**, si `contacts-page-title` est retenu : « L'onglet du navigateur de la page *Carnet d'adresses* porte son nom, en français aussi (« Carnet d'adresses » au lieu de « Contacts »). »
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
- **Tests retouchés hors de la déclaration du kickoff** (admis : ils ne servent qu'à accompagner le correctif) : `frontend/src/routes/(app)/users/users-roles-page.test.ts` (`:157`, `:182`, § *Tests*) ; si Q3 retient `contacts-page-title`, `frontend/tests/e2e/company-name-header.spec.ts:61`.
- **Pas touchés** : `crates/kesh-api/tests/textes_coherents.rs` (condition de #2206 non remplie, Q2) ; `LinkSettlementModal.svelte` (§ 4) ; `routes/design-system/+page.svelte` (hors lot, Q2) ; aucun `.tex`, aucun PDF, ni CHANGELOG ni `sprint-status.yaml`.

**Recoupements** : la branche `epic/72-comptes-clients` (epic ouvert) montre un diff sur `contacts/+page.svelte` contre sa base commune, mais ce diff est déjà dans `main` par squash (ex. `isClientLocked`, présent ici à `:1411`, publié en v0.28.0) : aucun recoupement réel établi ; à recontrôler à l'étape 0 (`git diff origin/main...origin/epic/72-comptes-clients -- <fichier>` contre le contenu actuel). Aucune autre branche ouverte ne touche les fichiers de la story hors catalogues (contrôlé ce jour contre `epic/113-securite`, `epic/70-factures-recurrentes`, `epic/80-baux-loyers` ; en passe 1 aussi contre les Epics 68 et 79, la branche `beat/epic-56` et les fiches 114-1, 114-2, 114-3, 114-5, 114-6, qui ne partagent que les catalogues et `sitesTotal`). **La story 113-3** (même release, branche locale `story/113-3-mot-de-passe-et-vol-de-jeton`) modifie aussi les **quatre `messages.ftl`**, dans un bloc éloigné (fr-CH vers `:4255`, journal d'audit) : aucun conflit de texte attendu ; s'il en vient un, les deux côtés se gardent. *Règle de splitting* : cinq domaines du frontend (bank-import, users, contacts, reconciliation, shared), dont le code de production ne change que par des libellés et des commentaires (`shared` : un fichier de test seulement, qui ne compte pas comme module), **plus le crate `kesh-i18n`** (catalogues compilés dans le serveur) : **cinq modules de production** au sens de CLAUDE.md (bank-import, users, contacts, reconciliation, `kesh-i18n`), sous le seuil (« plus de cinq »).

## Angles morts assumés

- La garde de source est une liste fermée : un texte en dur ajouté ailleurs n'est pas vu (la garde générale ne lit pas les nœuds de texte, choix chiffré de la 23-3b).
- Si Q1 est refusée : les 19 sites (12 messages) du script de la page Utilisateurs restent en français, tracés par une issue neuve.
- #2206 : un nom de trois lettres n'est pas vu par G26 ; la part « garde » reste tracée par une issue (neuve, ou #2206 recadrée), selon Q2 — jamais par la seule fiche.

## Change Log

- 2026-12-24 : fiche rédigée (Opus 5.5), aucune passe de validation encore. 9 issues retenues (8 fermes, 1 conditionnelle), aucune sortie ; recomptes : #1777 48 textes de balisage (9 dans l'issue), #1779 4 sites (2 dans l'issue), #2206 quatre locales (trois dans l'issue), #2210 prémisse de l'avis partiellement inexacte.
- 2026-12-24 — **Validation, passe 1 (Fable 5.2)** (rapport `kesh-gate-logs/e114/validation-114-4-p1.md`, sur la tête `2990275fe`) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 9 LOW** (13). Chaque prémisse relue au code du worktree avant remède (`grep -nF`, lecture) ; **13 retenus, 0 écarté**. Remèdes, en un lot :
  - **M1** (test existant qui rougit) : `users-roles-page.test.ts` moque `i18nMsg` par la clé (`:13`) et cherche `name: 'Modifier lecteur'` (`:157`, `:182`) — confirmé ; la phrase « verts sans retouche » est remplacée par l'inventaire des moques (cinq familles) et la retouche prescrite (bouton cherché dans `user-row-lecteur`) ; le fichier entre aux *Fichiers touchés* comme test admis.
  - **M2** (#1092) : `GroupSettlementModal`/`GuardedGesture` à cinq variantes (`ReconciliationProposals.svelte:553-558`, `:671`) — confirmé ; prémisse corrigée, texte sans nombre (« tous ces gestes »), énumération `:7-8` complétée de *Régler des factures…*.
  - **M3** : `BankProfileForm.svelte:152` `'Erreur inattendue.'` — confirmé ; ajouté au § 1 (réemploi d'`error-unexpected`, aucune clé neuve), à AC1, à la garde de source et au grep de la tâche 8 ; Story et notes de version écrites selon Q1 (jamais « entièrement » pour la page *Utilisateurs* si Q1 est refusée).
  - **M4** : branche recommandée de Q1 spécifiée au **§ 2-bis** (19 sites, 12 messages, 11 clés neuves + `error-unexpected`, arguments, références de vocabulaire, garde, tests qui lisent ces messages), pour être couverte par la passe 2.
  - **L1** : 31 clés neuves `users-*` (30 écrit) ; total de la story recompté : 43 clés neuves hors Q1 et Q3 (10 + 31 + 2). **L2** : quatre appels `i18nMsg`, non cinq (`:19` est l'import). **L3** : 128 fichiers au périmètre de G26 (169 sans exclusion, 123 hors tout `_bmad-output`), non 121 ; conclusion inchangée. **L4** : grep d'AC6 et de la tâche 8 élargi à `aucune modale` (`:916` échappait) ; `LinkSettlementModal.svelte:181` écarté d'avance, motif écrit. **L5** : clés de référence de-CH/it-CH/en-CH nommées au § 2 ; attribution du « voi » corrigée (décision du 2026-11-28 sur les refus ; #874 sortie de la 58-4). **L6** : la part « garde » de #2206 n'est plus fermée en silence — deux formes soumises à Q2 (issue neuve recommandée, ou #2206 recadrée) ; `design-system/+page.svelte:28` signalé hors lot. **L7** : Q3 réécrite (convention du code, onglet français changé, notes de version) ; **constat de la remédiation, à la relecture du code** : la prémisse « aucun test ne lit ce titre » est fausse — `company-name-header.spec.ts:61` attend `Contacts` dans le titre de `/contacts` ; la recommandation porte désormais sa retouche, l'alternative n'en demande pas. **L8** : recoupement de la 113-3 sur les quatre catalogues écrit (bloc éloigné, fr-CH `:4255`) ; `kesh-i18n` compté : cinq modules de production, sous le seuil. **L9** : rendu en-CH par `catalogueDe`, comparaison sur la liste explicite des clés neuves (non par préfixe), ternaires en deux appels littéraux.
  - **Questions** : aucune tranchée ; les défauts « sans réponse » des tâches (Q1 hors fiche, Q2 texte seul, Q3 recommandation) sont retirés — les tâches dépendantes sont marquées « en attente de Qn ». Arbitrages de l'orchestrateur appliqués (tests et replis hors kickoff admis et inventoriés) ; ceux sur `api-external.md`, `sauvegarde-et-restauration.tex` et #1580 sont sans objet pour cette fiche.
  - Une passe 2 est due (MEDIUM corrigés, contenu neuf du § 2-bis).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
