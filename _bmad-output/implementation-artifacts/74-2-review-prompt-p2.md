# Story 74-2 — revue de code, passe 2 (complète, trois lentilles)

Rédige en français. Tu es une passe de revue de code **adversariale**, en contexte frais, sur la story 74-2
(#1596 : la réception d'un versement de prestataire n'est plus écrite une seconde fois). Lecture seule.

## Ce que tu lis

- `CLAUDE.md` du dépôt : § *Review Iteration Rule* (toutes ses sous-sections), § *Pattern batch — FailedProposal
  per-proposal*, § *Migration breaking policy*, § *Priorités des défauts* ; `docs/agents-orchestration.md` § 6.
- La fiche : `_bmad-output/implementation-artifacts/74-2-versement-stripe-ecrit-une-fois.md` (décisions D1 à D8,
  AC1 à AC13, Notes de version, Dev Agent Record).
- Le diff de la story, ses seuls commits : `git diff f47be6645 1d314054c` (dans le worktree indiqué par
  l'orchestrateur), **plus** la remédiation de la passe 1 : `git show a18afa662` (posée après une reprise de l'epic,
  `1fda67771`, sans rapport avec la story). Le code final se lit dans l'arbre du worktree (`HEAD`).
- L'entrée « Revue de code P1 » du Change Log de la fiche : ses six findings et leurs remèdes. **Relis chaque remède
  au code** : une remédiation peut introduire le défaut suivant (P1-3 change la signature de
  `refuse_if_posted_by_provider` : le compte du grand livre lu par la garde est-il exactement celui où la route
  écrit, dans `manual` comme dans `split` ? une erreur `NotFound` de la devise change-t-elle un statut HTTP ?).
  Ne répète pas un finding de la P1 déjà remédié, sauf si le remède est faux.

## Les trois lentilles (une seule passe, trois regards)

1. **Chasseur aveugle** — lis le diff comme un code inconnu : défauts de logique, d'erreurs, de SQL, de concurrence.
2. **Chasseur de cas limites** — chaque branche et chaque borne : transaction absente, déjà rapprochée, montant nul,
   autre devise, compte sans compte du grand livre, écriture contre-passée, lot vide, lot à 500, groupe de factures,
   doublons dans un lot, plusieurs écritures de versement de même montant.
3. **Auditeur des critères** — chaque AC de la fiche contre le code et les tests : est-il tenu, et un test le
   tuerait-il s'il cessait de l'être ?

## Axes à exercer (déclare au rapport ceux exercés et ceux non exercés)

1. **Le refus sous le verrou** : `refuse_if_posted_by_provider` dans `post_manual_once` et `post_split_once` est-il
   appelé après l'acquisition du verrou nommé du compte et après la relecture de la transaction, avant toute
   écriture ? Aucune lecture de table avant le verrou ? L'ordre des refus existants est-il préservé ?
2. **La lecture unique du lot** : `find_posted_by_provider_for_lot` est-elle lue **une fois**, sous le verrou, avant
   la boucle d'`accept_batch` ? Le filtre `status = Pending` ; l'équivalence avec `find_posted_by_provider` (première
   écriture, tri jours d'écart puis identifiant) ; doublons de transactions dans un lot ; coût (pas de lecture par
   proposition).
3. **`FailedProposal` par proposition** : le code neuf ne doit jamais escalader en `AppError` global dans un lot ;
   `details` porte `journalEntryId` ; le littéral `error_code: "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER"` est
   présent pour le relevé ; une erreur de la lecture du lot sort en erreur de lot (exception « 500 »).
4. **Le champ neuf `alreadyBooked.providerPostedCount`** : calculé sans lecture de plus, `≤ matchedElsewhereCount`,
   plafonné comme les autres, `> 0` si et seulement si les gestes d'écriture sont refusés (même texte SQL) ;
   sérialisation camelCase ; type TypeScript obligatoire ; `null` dans les mêmes cas qu'avant.
5. **Le texte SQL** : `PROVIDER_LINK`, `EntrySqlMode::PostedByProvider`, filtre `company_id`, injection, index ;
   le test unitaire du texte.
6. **Mapping d'erreur** : `DbError::BankTransactionPostedByProvider` → `409` avec `details { bankTransactionId,
   journalEntryId }`, message traduit (quatre locales, repli fr-CH égal au catalogue) ; aucun autre chemin qui
   mapperait cette erreur en 500.
7. **Écran** : `isPostedByProvider`, l'avertissement (singulier, pluriel, précédé de la phrase (a)), les trois
   boutons désactivés (`disabled`, `title`, `aria-describedby`), `selectedFlagged(forAccept)` (le rejet garde sa
   confirmation), libellés de `failed[]` des deux codes, `EXPECTED_KEYS`, `sitesTotal`.
8. **Tests** : les tests neufs tueraient-ils les mutations nommées (garde retirée, table du lot ignorée, garde au
   pré-vol, `PROVIDER_LINK` retiré) ? Sondes positives réelles ? Test de course (AC7) bien ordonné ? Tests muets ?
9. **Documentation** : `docs/api-external.md` (§ *Déjà comptabilisée*, routes `manual`/`split`, tableau des codes,
   § Stripe) et **le manuel FR `docs/manual/fr/user-manual.tex`** contre le code : chaque phrase qui décrit le refus,
   les boutons, les limites (D8) et le remède est-elle vraie ? (Aucun PDF n'est commité : contrôler le `.tex`.)
   Le changement de contrat est-il annoncé comme tel (même genre que la 74-1) ?
10. **Règles du dépôt** : aucune migration, aucune ligne au `CHANGELOG.md`, aucun PDF, i18n quatre locales,
    commentaires devenus faux corrigés (AC12), DRY (symétrique déjà existant ?).

## Règles du rapport

- Chaque finding : identifiant `P2-n`, sévérité (`CRITICAL`, `HIGH`, `MEDIUM`, `LOW`), fichier et ligne, extrait
  `grep -nF` copié qui prouve la présence ou l'absence, scénario concret de défaut, remède proposé, et **« dans le
  périmètre de la story » ou « hors périmètre »**.
- Un tableau final C/H/M/L.
- La liste des **axes exercés** (avec les lignes relues) et des **axes non exercés**. Un « 0 finding » sans cette
  liste ne compte pas.

## Interdits

Lecture seule. Aucune commande qui écrit, compile ou exécute : ni `cargo`, ni `npm`, ni `npx`, ni `python3`, ni
`docker`, ni `curl`, ni `scripts/*.sh` (`scripts/prepare-release.sh` compris), ni `git checkout|stash|commit|reset`.
Aucune redirection (`>`, `>>`, `tee`), aucun fichier temporaire. Les seules commandes permises : `git diff`,
`git show`, `git log`, `grep`, `sed -n`, `cat`, `ls`, `wc`. Le seul fichier que tu écris est ton rapport, au chemin
que te donne l'orchestrateur, par l'outil d'écriture.
