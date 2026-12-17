# Prompt de la revue de code P2 — story 99-1 (conflit de version d'un contact, #1370)

Passe **complète** (non ciblée), **modèle Sonnet** (la P1 était Opus : l'alternance est respectée), **contexte frais**. Le développement (Sonnet 5.5) a livré sur la branche
`story/99-1-contact-conflit-saisie-gardee`, partie de la branche de release du 2026-12-11. Frontend, onze clés de catalogue
(quatre langues) et manuel : **ni Rust, ni migration, ni changement de l'API**.

## Mission

Relis, comme un relecteur adversarial, ce que la story ajoute :

```sh
git diff c3c55a372...HEAD -- frontend crates/kesh-i18n docs/manual
```

La P1 (Opus) a rendu 0 CRITICAL / 0 HIGH / 1 MEDIUM / 2 LOW, plus un LOW repris par l'orchestrateur ; ils sont remédiés dans les commits
`9ff343654` et `b5855b230` (lis-les à part, avec une attention double : *la sévérité se déplace vers ce qu'on vient d'écrire*) :
M1 (M10 n'est pas équivalente : `editing = c` est le proxy de la ligne de la liste ; test « liste illisible »), L1 (JSDoc de `getContact` et
écart 2 : `retry: false` n'évite que le rejeu, le bandeau « service dégradé » s'allume quand même), L2 (champ masqué par le type saisi,
angle mort assumé et règle R492 du manuel), L3 (le succès et les refus d'un envoi vérifient `editSeq` ; `formSubmitting` remis à zéro
à chaque ouverture ou fermeture, et le `finally` d'un envoi périmé n'y touche plus ; mutations M-L3a, b, c).
Les commits de la story : `279f42da5` (rouge), `da78f945d` (correctif), `a709831cf` (manuel, test M-seq), `bbef9e8a9` (dernier commit de code de
production : `getContact(id, call?)` et `retry: false`), `ce6035803` (E2E, `data-testid`), puis les deux de la remédiation P1. Lis aussi chaque commit séparément
(`git show <commit> --stat`) : la sévérité se déplace vers ce qu'on vient d'écrire.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent, ils ne se codent pas*, § *Priorités des
défauts*, § *Recette visuelle*, § *Toute règle visible s'écrit au manuel*), `docs/agents-orchestration.md` § 6, la fiche
`_bmad-output/implementation-artifacts/99-1-contact-conflit-saisie-gardee.md` (comportement voulu, AC1 à AC14, angles morts,
**Dev Agent Record : écarts, mutations, gates**), et le motif repris : `frontend/src/lib/features/settings/company-conflict.ts`,
`CompanyConflictNotice.svelte`, `frontend/src/lib/features/bank-accounts/bank-account-conflict.ts`,
`frontend/src/routes/(app)/bank-accounts/+page.svelte` (`resolveEditConflict`, l. 1126-1186).

## Captures jointes (à ouvrir, avant et après au même cadrage)

Dossier `kesh-gate-logs/s99-1/`, voisin du dépôt : `avant/` et `apres/`, quatre états (`conflit-formulaire`, `deja-enregistrees`,
`relecture-impossible`, `archivage`), chacun en français et en allemand (`-de`), 1280 × 1950 px, et la page `avant-apres.html` qui
les met côte à côte. Ouvre-les toutes. Le formulaire s'y lit en entier (le dialogue défile à 900 px de haut : comportement existant).

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC.** Pour chacun des AC1 à AC14, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait est un
   finding. Les tests portent leur mutation dans leur titre (M1 à M16, M-seq, M-L3a à c) : le tableau du Dev Agent Record dit ce que chacune
   rougit ; **vérifie au code** qu'une mutation donnée rougirait bien le test nommé (lis la ligne mutée et l'assertion) ; **M10** est désormais tuée par
   le test « liste illisible » : le prouve-t-il vraiment (la liste est-elle rendue illisible *avant* le conflit) ? **M-L3b est déclarée non prouvée**
   (garde défensive, `formErrorShown` masque l'erreur) : est-ce exact, ou un test peut-il la tuer ?
2. **Courses et jeton `editSeq`** (`+page.svelte`, `resolveEditConflict`, et le `$effect` sur `formOpen`, qui remet aussi `formSubmitting` à zéro). Réponse tardive
   du 409 ou de `getContact` après fermeture (bouton, Échap, clic hors cadre), après ouverture d'un autre contact, après réouverture du
   même contact ; `formSubmitting` remis à `false` par le `finally` d'un envoi périmé pendant qu'un autre formulaire est ouvert ;
   `loadContacts()` qui rend la main après la fermeture ; succès, refus (IDE, numéro de client, `ILLEGAL_STATE_TRANSITION`, erreur générique) et erreur inattendue d'un envoi dont le formulaire est fermé ou remplacé ; le conflit 409 d'un envoi périmé (`resolveEditConflict` a sa garde) ; une création ; second envoi pendant la relecture (le bouton est-il bien inactif ?).
3. **La règle de la 34-6 appliquée au contact** (`contact-conflict.ts`). Les 18 champs dans l'ordre du formulaire ; valeurs vides de
   la source (personne / entreprise) ; `already-saved` jugé avant le type changé ; type changé **par la saisie** puis `adoptStoredField`
   (un champ `name` repris pour une personne, `salutation` `''` → `Neutre`) ; pays (`normalizeCountry`, `unknownCountryCode` après une reprise) ;
   IDE formaté à l'affichage, comparé sans séparateurs ; e-mail, téléphone, rue : `trim()`. Cherche un champ que le formulaire envoie et que
   la comparaison ne voit pas (le `payload` de `submitForm` contre `contactConflictValues`).
4. **Conditions de paiement, un seul champ.** `paymentConditionOf`, `normalizePaymentCondition` (`days:030` = `days:30` ; `days:` suivi
   d'un non-nombre), l'adoption des deux champs ensemble, la ligne posée sous *Délai* ou sous *Conditions* d'après `storedDays`, le champ
   texte désactivé quand le délai est renseigné (la ligne « Enregistré entre-temps : 30 jours » s'affiche-t-elle quand même ?), l'envoi
   suivant (`defaultPaymentTerms: null` quand un délai est posé).
5. **Les autres refus et l'archivage inchangés** (AC9, AC10) : `IDE_ALREADY_EXISTS`, `CLIENT_NUMBER_ALREADY_EXISTS`,
   `ILLEGAL_STATE_TRANSITION`, une création (jamais de version) ; le dialogue de conflit de l'archivage (`conflictOpen`, `reloadAfterConflict`).
6. **`contacts.api.ts`** : `getContact(id, call?)` ; les autres appelants (`grep -rn "getContact(" frontend/src`) ne changent pas ;
   `{ retry: false }` : n'évite que le rejeu ; le bandeau « service dégradé » s'allume quand même (`api-client.ts`, `fetchWithRetry`) : la JSDoc et l'écart 2 le disent-ils exactement ?
7. **Catalogues** : onze clés `contact-conflict-*` dans fr-CH, de-CH, it-CH, en-CH (parité, ordre, sens, **aucun `ß`** en allemand de Suisse,
   traductions « Neu laden », « Ricarica », « Reload »), variables passées par le troisième argument d'`i18nMsg` (jamais `.replace()`),
   `sitesTotal` de `i18n-keys.test.ts` (4314 → 4331 : recompte-le depuis la source, avec son périmètre), `sitesNonResolus` inchangé.
8. **Accessibilité et allure**, sur les captures : région vive présente dès l'ouverture et vide ; `role="alert"` de la relecture impossible
   et du type changé ; les lignes « Enregistré entre-temps » (orange) et « Repris… » (grise) se distinguent-elles ; rien ne déborde ; l'allemand.
9. **Le manuel** (`docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, sous-sous-section « Si le contact a changé entre-temps »,
   `sec:conflit-contact`, **R480 à R492**) contre le code, règle par règle : chacune dit-elle ce que fait l'écran, une règle visible
   manque-t-elle (refus, bornes, imputation, droits) ? Les renvois `\S\ref{sec:conflit-societe}` et `\S\ref{sec:conflit-compte-bancaire}`
   résolvent-ils (`grep -rn "label{sec:conflit-" docs/manual/fr/chapitres`) ? **Les numéros R480 à R492 sont-ils libres** sur toutes les
   branches (`git grep -I "% R48[0-9]\|% R49[0-9]" $(git for-each-ref --format='%(refname)' refs/heads refs/remotes)`) ? Cherche, dans les deux manuels
   français **et dans les trois autres langues**, une phrase devenue fausse (« le formulaire se ferme », « Recharger » du contact, conflit de
   version d'un contact). **PDF compris, aplatis avant de greper** : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`
   (sortie standard seulement) ; les PDF ne portent pas encore le texte neuf, et c'est voulu (régénérés à la release) : vérifie qu'**aucun PDF
   n'est dans le diff**. Mesure de langage clair : `scripts/langage-clair.py` écrit-il quoi que ce soit ? (non : il est interdit ci-dessous,
   lis le chiffre du Dev Agent Record ; R492 ajoute une phrase de 23 mots au plus.) La règle R492 (champ masqué par le type saisi) est-elle exacte contre le code ?
10. **Tests et E2E.** Sonde positive avant chaque assertion d'absence (le dialogue de conflit s'ouvre bien pour l'archivage) ; le mock
    d'`i18nMsg` interpole les arguments (le dit-il ?) ; `setTimeout(…, 60/80)` qui attendent une absence : prouvent-ils quelque chose ;
    le cas E2E de `contacts.spec.ts` (écriture « d'un autre » par l'API, `data-testid`, nettoyage par archivage) ; la garde
    `e2e-selecteurs-traduits.test.ts` ; l'état du dépôt de tests après le rouge (`279f42da5`) : les rouges l'étaient-ils pour la bonne raison ?
11. **Propagation** (grep de la valeur) : `OPTIMISTIC_LOCK_CONFLICT`, `conflictOpen`, `reloadAfterConflict`, `Recharger` en dur
    (`InvoiceForm.svelte:1477` est hors story, déclaré), `contact-conflict-` dans le code, les tests, les catalogues et le manuel ; un commentaire ou une
    phrase devenus faux ; **aucun chemin de la station ni donnée réelle** dans un fichier versionné (`grep -rn "/home/" <fichiers du diff>`).
12. **Chiffres du Dev Agent Record** : recompte ceux qui se recomptent depuis la source (12 + 36 tests de la story, `sitesTotal`, 18 champs,
    11 clés, nombre de commits, R480 à R492 = 13 règles, tableau des mutations), avec leur périmètre.
13. **Angles morts** : ceux de la fiche (§ *Angles morts assumés*, dont le champ masqué par le type saisi) sont-ils bien des cas rares qui ne faussent ni comptes ni données ? Un finding qui en
    relève s'écrit, il ne se code pas.

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `merge-tree`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree` ; pas de `sed -i`,
  de redirection (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3` (donc pas de `scripts/langage-clair.py`), `cargo`, `npm`, `npx`, `vitest`,
  `playwright`, `docker`, `make`, `curl` ; pas de `scripts/prepare-release.sh` ni d'autre script mutant ; `pdftotext` vers la sortie standard seulement.
- Aucune écriture sur GitHub (`gh` en lecture seule : `gh issue view 1370`). Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le correctif proposé ; puis la
liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe. Un finding CRITICAL ou HIGH qui affirme une
absence se vérifie par `grep -nF` avant d'être rapporté. Un cas rare qui ne fausse ni les comptes ni les données s'écrit, il ne se code pas. Les LOW
hors périmètre (autre module) se listent à part, pour l'orchestrateur.
