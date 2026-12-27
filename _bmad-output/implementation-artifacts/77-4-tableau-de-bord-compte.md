# Story 77-4 : chapitres « Tableau de bord » et « Gestion de votre compte » en langage clair (#1507)

Status: done

*Fiche courte du 2026-12-27, branche `docs/77-4-tableau-de-bord-compte`, partie de `main` (`d739ad788`). Aucun code, aucune migration,
aucune clé i18n, aucun E2E. Seuls les `.tex` se commitent.*

## Motif

*Tableau de bord* compte 86 phrases de 25,1 mots en moyenne, 34 au-dessus de 25 mots, la plus longue de 66, sans les trois parties du
guide. *Gestion de votre compte* énumère les *Paramètres* sans dire qui règle quoi, et redit la récupération du mot de passe, déjà
écrite à *Premiers pas*. Mesures : `scripts/langage-clair.py mesure`.

## Périmètre

| Fichier (`docs/manual/fr/chapitres/utilisateur/`) | Sort |
|---|---|
| `tableau-de-bord.tex` | réécrit : dix sections en trois parties |
| `gestion-de-votre-compte.tex` | réécrit : trois sections |
| `bienvenue-dans-kesh.tex` | deux lignes de plus à la note des chapitres réécrits |
| `annexes.tex` | paragraphe « Version 0.21.0 », qui reçoit la mention de version sortie du corps |

Étiquettes gardées : `sec:tableau-de-bord`, `sec:graphiques-accueil`, `sec:solde-comptable`, `sec:gestion-compte`, `sec:cles-api`.
Étiquettes neuves : `sec:graphique-mois`, `sec:tuile-factures`, `sec:releve-et-ecart`, `sec:page-parametres`. Les marqueurs se numérotent
par chapitre, comme aux 77-13 et 77-14 ; R1747 et R1775 restent.

La liste fermée du langage clair (D16) n'existe pas encore (77-1c non développée) : rien à y retirer. `chapitres.txt` ne change pas.

**Recoupements** (`git diff --name-only main...`) : `story/118-8-lot-de-rappels-delai` ne touche aucun de ces fichiers ;
`story/116-6-nom-du-payeur` ajoute une ligne à la note de `bienvenue-dans-kesh.tex` et une entrée au glossaire d'`annexes.tex` (garder les
deux côtés).

## Relevé des règles

Préfixes : `frontend/src/lib/features/homepage/`, `frontend/src/routes/(app)/`, `crates/kesh-report/src/`,
`crates/kesh-db/src/repositories/`, `crates/kesh-api/src/`.

### Tableau de bord

| Règle | Contenu | Preuve |
|---|---|---|
| R001 | Mêmes chiffres pour tous ; boutons et compteur « à rappeler » réservés | `+page.svelte:2-5, 32-34, 118-126` ; `OpenInvoicesCard.svelte:65-81` ; `RecentEntriesCard.svelte:55-59` |
| R002 | Un échec de chargement se dit | `+page.svelte:89-116` ; `RecentEntriesCard.svelte:27-30` |
| R003 | Tuile bancaire absente sans compte en service (absent de l'ancien texte) | `+page.svelte:110, 160-166` |
| R004 | Produits et charges du journal, non la banque | `homepage_summary.rs:330-346` |
| R005, R006 | Totaux du compte de résultat, sauf compte miroir de sens inverse | `homepage_summary.rs:296-297, 330-346` ; `sec:rapports-miroirs` |
| R007 | Avoir en revenus négatifs | `homepage_summary.rs:332-333` (crédit − débit) |
| R008 à R011 | Paires du même exercice écartées, à cheval comptées | `homepage_summary.rs:344, 384` (`REVERSAL_PAIR_EXCLUSION`) |
| R012 | Pas d'écriture de clôture | repris de l'ancien texte ; `routes/fiscal_years.rs` (la clôture change le statut) |
| R013 | Liste des exercices, mention « (Clôturé) » | `HomepageCharts.svelte:36-42` ; `fiscal-year-labels.ts:13` |
| R014, R015, R018 | Exercice du jour, sinon dernier terminé, sinon aucun | `homepage_summary.rs:200-213, 267-280` ; `HomepageCharts.svelte:57-60` ; `FiscalYearPicker.svelte:36-38` |
| R016, R017 | Choix non retenu, tuiles indépendantes | `+page.svelte:53, 75-78, 128-135` |
| R019, R020 | Échecs séparés de la liste et des graphiques | `+page.svelte:60-87` ; `HomepageCharts.svelte:43-56` |
| R021 | Un mois par mois civil touché | `homepage_summary.rs:406-422` |
| R022 | Étiquettes : 12, 36 mois | `homepage-charts.ts:317-334` |
| R023, R024, R028 | Barres nulles ou négatives, zones de survol, état vide | `MonthlyBarsCard.svelte:71-99, 164-174, 228-232` |
| R025 à R027 | Clavier, doigt, lecteur d'écran | `MonthlyBarsCard.svelte:81-85, 126-150, 251` |
| R029, R033 | Disposition à 1440 et 1024 pixels | `MonthlyBarsCard.svelte:103, 125, 191` ; `HomepageCharts.svelte:62-68` |
| R030 à R032, R034 | Total de l'exercice | `MonthlyBarsCard.svelte:56-60, 190-225` ; `homepage_summary.rs:296-297` |
| R035, R036, R041 | Ordre, couleurs, *Autres*, liens | `ExpensePieCard.svelte:134-163, 206-227` |
| R037, R038, R042 | Comptes créditeurs, base des parts, état vide | `homepage_summary.rs:386, 427-459` ; `ExpensePieCard.svelte:46-61, 230-250` |
| R039, R040 | Arrondi à une décimale, part minimale 0,045 rad (0,72 %) | `homepage_summary.rs:464-469` ; `homepage-charts.ts:481` |
| R043 | Un clic ouvre le détail dans le même onglet | `homepage-charts.ts:352-355` ; `MonthlyBarsCard.svelte:133` ; `ExpensePieCard.svelte:101` |
| R044 | Cinq écritures, par date puis numéro | `+page.svelte:91` ; `journal_entries.rs:1679-1683` ; `kesh-core/src/listing/mod.rs:35-40, 75-80` |
| R045 à R047 | Factures ouvertes, échues, à rappeler ; échec muet | `OpenInvoicesCard.svelte:34-76` ; `+page.svelte:118-126` |
| R048 à R050, R1775 | Solde du compte lié, dernière écriture, total, compte non lié | `bank_accounts.rs:2321-2383` ; `BankAccountsCard.svelte:45-69, 97-119` ; `homepage.ts:33` |
| R051 | Compte clos hors de la tuile | `+page.svelte:110` |
| R052 | Refus du compte débiteurs ou créanciers désigné | `routes/bank_accounts.rs:1349, 1687, 1828` |
| R053 à R055 | Relevé de référence, relevé sans solde, compte non lié | `bank_accounts.rs:2366-2375` ; `BankAccountsCard.svelte:70-77` |
| R056 à R058 | Dates de valeur corrigées pour les seules transactions rapprochées ; écart si la fin du relevé tombe entre les deux dates | `bank_accounts.rs:2324-2354, 2426-2470` |
| R059 | Compte partagé, archivés et clos compris | `bank_accounts.rs:2376-2381, 2418, 2432-2434` |
| R060 | Annulation faite avant la 0.21.0, datée du jour ; l'écart cesse avec un relevé qui couvre cette date | `CHANGELOG.md`, 0.21.0, *Modifié* ; `bank_accounts.rs:2325-2330, 2368-2375` ; `routes/reconciliation.rs:7032` (l'annulation d'aujourd'hui prend la date de l'écriture) |
| R061 | Deux ou quatre décimales | `homepage-charts.ts:361-364` |

### Gestion de votre compte

| Règle | Contenu | Preuve |
|---|---|---|
| R001 | Ni profil ni liste de sessions | `frontend/src/routes/(app)/` : aucune route de ce genre |
| R002 à R014, R027 | Sections de la page et rôle qui les règle | `settings/+page.svelte:971-1580` ; `kesh-api/src/lib.rs:590-617` |
| R015 | Boutons montrés à tous | `settings/+page.svelte:1360-1383, 1412-1428, 1497-1503, 1529-1545, 1566-1569`, sans condition de rôle |
| R016 | Levée du verrou, réouverture : Administrateur | `lib.rs:592-614` |
| R1747 | Page non chargée | renvoi `sec:liste-non-chargee` |
| R017 | Comptable et Administrateur | `lib.rs:1437` |
| R018 à R026 | Secret unique, portée, rôle courant, expiration, révocation, liste, réparation | `routes/api_keys.rs:105-250` ; `auth/api_key.rs:123, 181` ; `middleware/rbac.rs:58` ; `settings/api-keys/+page.svelte` ; `kesh-db/.../companies.rs:405-414` |

## Retiré ou corrigé

- « Les indicateurs plus riches (…) sont prévus pour une version ultérieure » : promesse, retirée.
- La récupération du mot de passe (serveur d'envoi, adresse) : redite de `sec:retrouver-mot-de-passe`, remplacée par un renvoi.
- « pour les administrateurs, les utilisateurs » : la section se montre à tous, seule sa page est réservée. Le tableau le dit.
- Numéro d'issue (« #528 ») et mention « avant la version 0.21.0 » : hors du corps ; la seconde va à l'annexe.

## Défauts du code vus en chemin (non corrigés)

- *Paramètres* montre à tous les rôles des boutons *Gérer* (Clés API, Utilisateurs, Taux de TVA, TVA, Modèles d'e-mail, Rappels débiteurs)
  et le formulaire du verrou, que leur rôle leur refuse. Contraire à la décision du 2026-12-15.
- *Saisir une écriture* et *Créer une facture* ouvrent la liste, non le formulaire (`RecentEntriesCard.svelte:56`,
  `OpenInvoicesCard.svelte:78`).
- Titre d'onglet « Accueil - Kesh » en français dans les quatre langues (`+page.svelte:139`).
- `annexes.tex`, version 0.25.0 : la phrase sur l'article au taux de TVA désactivé est écrite deux fois.
- `docs/api-external.md` se dit décrire la v0.22.0.

## Notes de version

Manuel utilisateur : les chapitres « Tableau de bord » et « Gestion de votre compte » sont réécrits en langage clair. Un tableau dit qui règle
chaque section des *Paramètres*.

## Dev Agent Record

- Marqueurs de règle distincts, comptés par `langage-clair.py structure` : 62 (*Tableau de bord*), 28 (*Gestion de votre compte*).
- `langage-clair.py mesure`, avant → après. *Tableau de bord* : 86 phrases, 25,1 mots en moyenne, 34 au-dessus de 25 → 154 phrases, 11,7
  mots, aucune. *Gestion de votre compte* : 14 phrases, 18,3 mots, 4 au-dessus → 95 phrases, 7,3 mots, aucune. Glossaire : 0 terme ;
  structure : 0 erreur.
- `make user` sur une copie hors du dépôt : code 0, aucune référence indéfinie ni double. Pages des deux chapitres regardées ; un tableau
  insécable laissait une demi-page blanche, corrigé par `xltabular`.
- `cargo test -p kesh-api --test textes_coherents`, rejoué après la remédiation P1 : 81 réussis, 0 échec. Ni gate complet ni E2E : aucun code touché.
- Capture `dashboard.png` : toujours à prendre (marque `TODO` conservée).
- Rien n'est poussé. Recette (PDF, mesures) : `kesh-gate-logs/e77/77-4/`.

## Change Log

- 2026-12-27 : fiche, réécriture, garde verte ; à relire.
- 2026-12-27 : revue de code P1 (complète, Sonnet) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW. Les onze prémisses, relues au code, sont exactes ;
  tout est corrigé en un lot.
  - M1 (R044), M2 (R043), M3 (R058) : règles fausses, réécrites. L1 à L3, L5, L7, L8 : phrases corrigées.
  - L4 : les trois renvois d'`import-bancaire.tex` visent `sec:releve-et-ecart` ; celui de `comptes-bancaires.tex` va sur la branche de la 77-8.
  - L6 (R060) : gardée au corps, en deux phrases courtes. Une annulation faite avant la 0.21.0 reste en base à sa date ; l'écart se voit
    encore aujourd'hui sur un compte dont le dernier relevé se termine avant elle, et la montée directe part de versions plus anciennes. Le
    texte dit aussi quand il cesse. Le renvoi à l'annexe est retiré : son entrée sortira des quinze versions.
  - Contrôles : mesure, glossaire et structure à 0 sur les deux chapitres ; `make user` code 0, aucune référence indéfinie ; garde des
    textes 81 sur 81. Une passe ciblée suit.
- 2026-12-27 : passe P2 (ciblée, Opus) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, corrigés sur la branche de la 77-8.
  - L4 : dans la définition de l'*Écart*, « ce solde à cette date, moins celui du relevé ». L5 : annexe, version 0.21.0, « peut laisser un écart ».
  - Contrôles : ceux de l'entrée P2 de la fiche 77-8, sur le même arbre.
- 2026-12-27 : passe 3 courte (Sonnet) sur `7a97441b3`, 0/0/0/1 (R418, cas rare : échéance et conditions vidées à la main à la création ; angle mort assumé). Revue terminée. Modèles : Sonnet, Opus, Sonnet.
