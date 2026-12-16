# Epic 106 — Corrections de bugs

*Kickoff rédigé le 2026-12-15 (Sonnet 5.5), planification seulement : aucun code, aucune fiche de story, aucune écriture sur GitHub, aucun courriel.* Branche `epic/106-corrections-bugs`, **partie de `origin/main` à `9d8340f3d`** (et non de l'Epic 101). Release visée : **v0.27.0 si l'epic est prêt avant la coupure du samedi 2026-12-19 à midi, sinon la suivante (v0.27.1)** (numéros **provisoires** jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Sans migration.** Le contrat de l'API ne change pas, **sauf peut-être à la 106-2** (⚠️ en question à Guy, Q1 de la fiche ; voir *Migration et contrat de l'API*).

## Décisions du Project Lead (2026-12-15)

**Décisions du soir (« ok » de Guy à quatre recommandations de l'orchestrateur)** :
- **#2049 (106-1)** : Kesh **démarre quand même** et **signale à l'administrateur** les fiches de client fautives ; il ne quitte plus au démarrage.
- **#2090 (106-3)** : le bouton « Restaurer le défaut » est **désactivé** sur un niveau hérité, avec la mention « reprend le modèle générique ».
- **#936 passe en P1** (l'orchestrateur change le label) : elle se corrige **après la fusion de la PR #1997** de Beat (`routes/reconciliation.rs` recoupe) ; elle entre ici comme **story 106-10, hors du compte des huit** (voir *Stories et issues* et *Dépendances*).
- **#1929** (export CSV de l'échéancier) : elle entre dans l'**Epic 105** (story 105-9), non ici. Pour une vraie fonctionnalité, un epic dédié de la v0.28.0 sera proposé plus tard.

- **Ouverture** : « peut-être rajoute une epic de correction de bugs supplémentaires qui pourrait être intégrée à cette release ou sinon à la suivante : le but est de sérieusement diminuer le nombre de bugs, tout en ajoutant des fonctionnalités supplémentaires. »
- **Règle ordinaire** : l'Epic 106 garde **une issue de comportement par story** (aucune dérogation ; la dérogation accordée le même jour vaut pour l'Epic 105 seulement).
- **Milestone** : les issues passent à v0.27.0 **au fil de leur entrée en story** (décision de Guy ; écritures GitHub faites par l'orchestrateur).

## But

Faire baisser le nombre de bugs ouverts par des défauts de comportement choisis **par impact pour l'usage réel** (Guy tient ses livres, émet des factures, paie par pain.001, tient des projets), **sans recoupement** avec les Epics 101, 105, 70 et 72 et avec la PR #1997 de Beat, sans migration. **Huit stories de correction, une issue chacune**, plus une story de solde. Le tri complet est dans `/home/gcorbaz/devel/kesh-gate-logs/e105/triage-105-106.md` (preuves au code de `main`, tailles, risques) ; toutes les issues retenues y sont **vraies sur `main`** (`e1d7c5172`).

**Fonctionnalité** : la demande de Guy porte aussi sur « des fonctionnalités supplémentaires ». Les trois candidates annoncées (#1984, #1985, #2056) sont **déjà livrées** dans les branches des Epics 99 et 100 (donc dans l'Epic 101) : rien à développer. La seule candidate sans migration trouvée dans `main`, **#1929**, entre dans l'Epic 105 (voir *Fonctionnalité*).

## Stories et issues

| Story | Issue | Nature | Décision | Modules (production) |
|---|---|---|---|---|
| **106-1-demarrage-numeros-client-collision** | **#2049** (bug, P2, milestone v0.27.0) et **#2133** (bug, P1, ouverte le 2026-12-16) | Kesh **ne démarre plus** quand des numéros de client en collision ou trop longs font refuser le backfill : `kesh-api/src/main.rs:243-269` `exit(1)`. **Chemin qui protège les données et la disponibilité : à coder** | **Décision de Guy (2026-12-15 au soir)** : Kesh démarre et signale à l'administrateur les fiches fautives ; plus de sortie au démarrage | `kesh-api` (`main.rs`, nouveau `demarrage`, nouveau `routes/client_number_issues.rs`, `routes/mod.rs`, `lib.rs`), `kesh-db` (`backfill.rs`), manuel d'administration et utilisateur ; **traite aussi #2133 (P1, restauration, archivé trop long)** |
| **106-2-designation-pdf-plusieurs-lignes** | **#1363** (bug, P2) | la désignation d'une ligne se coupe sur plusieurs lignes dans le PDF au lieu d'être tronquée à 44 caractères (`kesh-qrbill/src/pdf.rs:992`) ; une désignation qui imprimerait 45 rangées ou plus (une page de suite en offre 44) est refusée par le message existant | fiche réécrite sur le code paginé de #1374 (2026-12-16), en validation : voir ci-dessous | `kesh-qrbill` (`pdf.rs`, `types.rs` en doc-comment : **un seul module de production**) ; tests dans `kesh-qrbill` et `kesh-api` ; `README` du crate, manuel, `api-external.md` |
| **106-3-modeles-email-restaurer-defaut-herite** | **#2090** (bug, P2) | modèles d'e-mail : « Restaurer le défaut » sur un niveau hérité n'a **aucun effet mais l'annonce comme fait** (`email-templates/+page.svelte:382` ; le serveur est idempotent) | **Décision de Guy (2026-12-15 au soir)** : bouton désactivé, mention « reprend le modèle générique » | `routes/(app)/settings/email-templates`, `kesh-i18n` |
| **106-4-lots-paiement-au-dela-de-cent** | **#906** (bug, P3) | la liste des lots de paiement ne lit que les cent premiers (`payment-batches/+page.svelte:56`, `limit: 100`) : au-delà, les lots disparaissent de la liste (pain.001 est un usage réel) | pagination, selon la charte (50 lignes par page) | `routes/(app)/payment-batches` |
| **106-5-comptes-analytiques-409-reboucle** | **#1369** (bug, P3) | comptes analytiques (projets) : après un 409, le second clic reboucle, aucune relecture (`settings/projects/+page.svelte:123-126`) ; même motif que #984, déjà traité ailleurs | — | `routes/(app)/settings/projects` |
| **106-6-date-refusee-message-lisible** | **#950** (bug, P3) | projets et lots de paiement : une date refusée s'affiche « Erreur serveur (422) » (`api-client.ts:294` ; `<input type="date">` brut) | — | `lib/shared/utils/api-client.ts` (`parseErrorResponse`, **touche tous les appels**), `settings/projects`, `payment-batches` |
| **106-7-compte-bancaire-409-cloture-relecture** | **#1820** (bug, P3) | comptes bancaires : un 409 `BANK_ACCOUNT_CLOSED` à l'archivage ne déclenche pas de relecture (`bank-accounts/+page.svelte:1275-1287`) | — | `routes/(app)/bank-accounts` |
| **106-8-pdf-schema-numerotation-long** | **#293** (bug, P3) | un schéma de numérotation long déborde du bloc de métadonnées du PDF (`pdf.rs:405-430` : lignes système non bornées) | **après la 106-2** (même `pdf.rs`) ; **épreuve avant/après obligatoire** : seuls les numéros qui débordent aujourd'hui changent | `kesh-qrbill` (`pdf.rs`), `rendu_avant_apres.rs` |
| **106-10-reconciliation-lot-texte-sqlx** | **#936** (bug, **P1** depuis la décision du 2026-12-15 ; label changé par l'orchestrateur) | rapprochement par lot : `failed[].details.message` recopie le texte SQLx (`reconciliation.rs:880, 2471, 2535, 2738, 2780, 2841, 2874`) : fuite d'un texte interne ; règle « Pattern batch » du CLAUDE.md (`error_code` constant, jamais un texte interpolé) | **après la fusion de la PR #1997** (le fichier recoupe) ; **hors du compte des huit** ; un P1 passe en priorité dans la release suivante | `kesh-api` (`routes/reconciliation.rs`), tests |
| **106-9-solde-dette-epic** | — | story de solde | la dette des stories de l'epic. **Plafond : deux issues** (demande du Project Lead, 2026-12-15) | selon la dette |

**En réserve, sans story** (au-delà de huit) : **#1813** (sauvegarde automatique : un champ vidé devient 0 sans message ; S), **#2091** (modèles d'e-mail : un niveau hérité garde l'ancien texte ; S, même écran que #2090), **#1007** (échéancier : la fin d'un envoi ferme le dialogue d'une autre ligne ; S, mais page de l'Epic 100, donc seulement d'une branche qui la contient). Autres relevés du tri (non retenus ici) : #1018 et les réponses perdues #1358, #1359, #1368 s'écrivent au manuel (cas rares) ; #935 et #936 après la fusion de la PR #1997 ; #1400 après la décision Q1(c) de la 49-4b ; #2092 après l'Epic 72.

### La 106-2 (#1363), fiche existante

La fiche `fix-1363-designation-pdf` a été **rédigée et validée sur la page unique** (statut `ready-for-dev`), P2, v0.27.0, décision de Guy du 2026-12-12, sur la branche `origin/fix/1363-designation-pdf` (hors epic, sans code). **Elle a été reprise et réécrite** dans cet epic (`106-2-designation-pdf-plusieurs-lignes.md`, sur le code paginé de #1374 ; la fiche d'origine ne vaut plus que par son intention) : à lire par `git show origin/fix/1363-designation-pdf:_bmad-output/implementation-artifacts/fix-1363-designation-pdf.md` (un commit la porte : `b3216ade1`), puis à renommer `106-2-designation-pdf-plusieurs-lignes` à son entrée dans la branche d'epic (la clé `fix-1363-designation-pdf` du `sprint-status.yaml` de la branche d'origine devient `superseded`). **Ce que la fiche établit et que l'epic doit respecter** (état actuel de la fiche 106-2) :
- **les factures déjà figées gardent leurs octets** (`issued_invoice_pdf::get_or_freeze` relit le fichier et son SHA-256) : le correctif ne change que les PDF **rendus** après la livraison (facture validée non encore figée au premier téléchargement, regel d'un fichier absent par `refreeze`, envoi par courriel, avoir, rappel) ;
- la désignation s'imprime **entière, coupée en rangées de 87 mm** (décision de Guy du 2026-12-12), comme un commentaire ; une désignation est un bloc insécable qui passe entier à la page suivante (le PDF est paginé depuis #1374) ; **le seul refus** est celui d'une désignation de 45 rangées ou plus, par les messages et codes existants (aucun code ni message neuf) ;
- **⚠️ en question à Guy (Q1 de la fiche)** : la validation et tout PDF rendu de nouveau refusent une désignation de 45 rangées ou plus, que l'ancien code acceptait en la tronquant ; **aucun code d'erreur neuf** ; aucune pièce réelle n'est concernée ; la fiche recommande d'annoncer ⚠️ en une phrase limitée au cas exact (voir *Migration et contrat de l'API*) ;
- le seul scénario de référence qui change est **S7** de `rendu_avant_apres.rs` (désignation de 64 caractères, ≈ 90,7 mm : elle se coupe en deux rangées) : il sort de la comparaison, on ne régénère rien ;
- fait d'usage : deux vraies factures de Guy ont perdu une partie de leur désignation le 2026-12-12, et en production aucune ligne chiffrée d'une facture validée n'a de désignation de plus de 45 caractères : **le refus au rendu n'atteint aucune pièce réelle aujourd'hui** ; aucune donnée réelle ne figure dans la fiche, ni dans les tests ou captures.

La fiche est **à rejouer contre `main` au démarrage** (elle date du 2026-12-12 ; `main` a avancé : le commit `e1d7c5172` touche `kesh-qrbill/src/pdf.rs`), sans refaire sa validation entière : un contrôle de ses citations de lignes.

## P3/P4 proposés (règle « Tout epic intègre quelques issues peu coûteuses »)

L'epic est déjà composé d'issues de P3 à P2 des modules qu'il touche ; **#2091** (même écran que #2090, S) et **#1813** (texte et message seulement, S) sont les candidates les plus proches **sans règle métier changée** : elles restent en réserve parce que leur comportement est distinct (règle « une issue de comportement par story ») ; si Guy les accorde, #2091 entre **dans la 106-3** seulement avec son accord, #1813 va à l'epic de nettoyage. #2096 (texte seul du dialogue « Restaurer ») va à l'epic de nettoyage. **#1164** (Ctrl+S annoncé par le manuel, sans effet) est une **promesse fausse de la documentation** : elle se corrige vite, sans issue, par le retrait de la phrase au manuel (règle de Guy du 2026-12-05), dans l'epic de nettoyage ; coder le raccourci serait une décision de Guy.

## Ordre

1. **106-1** (#2049), première : Kesh qui ne démarre plus est la perte de disponibilité la plus grave du lot ; la piste est décidée (démarrer en signalant).
2. **106-2** (#1363), longue (L) : la fiche est prête, mais le travail PDF est le plus gros ; elle se mène **en parallèle** de la 106-1 si deux voies sont libres, puis la **106-8 après elle** (même `pdf.rs`).
3. **106-3** (#2090) : piste décidée (bouton désactivé).
4. **106-4**, **106-5**, **106-6**, **106-7** (frontend) : libres entre elles, **sauf** la 106-4 et la 106-6 (même page des lots de paiement : l'une après l'autre) et la 106-5 et la 106-6 (même page des projets) ; ordre : 106-4, 106-5, 106-6, 106-7. **La 106-6 touche `api-client.ts`**, partagé par tous les appels : revue sur l'ensemble des messages d'erreur existants.
5. **106-8**, après la 106-2, avec l'épreuve avant/après des factures déjà émises.
6. **106-10** (#936, P1), **dès que la PR #1997 est dans `main`** ; comme P1, elle passe en tête de la release suivante si elle n'a pas pu partir avec celle-ci. Elle ne retarde pas les autres.
7. **106-9**, la dernière (la 106-10 la précède si elle est faite).

**Si la coupure du samedi 19 ne tient pas**, l'epic part avec la **v0.27.1** (« sinon la suivante »), sans réduire ses stories ; les stories closes avant la coupure peuvent néanmoins être embarquées si l'epic est déclaré prêt (règle des deux epics prêts ou d'un P1). Si Guy veut une partie dans la v0.27.0, la réduction naturelle sort d'abord la **106-8**, la **106-6**, puis la **106-2** (la plus longue), et garde la **106-1**.

## Fichiers et modules touchés

- **Backend** : `crates/kesh-api/src/main.rs`, `crates/kesh-api/src/routes/client_number_issues.rs` (neuf), `routes/mod.rs`, `lib.rs`, `crates/kesh-db/src/backfill.rs`, tests `crates/kesh-api/tests/demarrage_binaire_numeros_client.rs` et `tests/common/binaire_serveur.rs` (neufs, patron `arret_propre.rs`) (106-1 ; `routes/admin.rs` n'est plus touché) ; `crates/kesh-qrbill/src/pdf.rs`, `crates/kesh-qrbill/src/types.rs` (doc-comment), `crates/kesh-qrbill/tests/rendu_avant_apres.rs` et ses fixtures (`tests/fixtures/avant-0.20.0/`, sans régénération), `crates/kesh-api/tests/{invoice_pdf_e2e,invoice_validation_pdf_e2e,invoice_frozen_pdf_e2e,pdf_avant_apres_e2e}.rs` (106-2, 106-8) ; **106-2 : aucun code de production dans `kesh-api` ni `kesh-i18n`** (au plus des doc-comments dans `invoice_pdf_service.rs` et `errors.rs`).
- **Frontend** (chemins relatifs à `frontend/src/routes/(app)/`) : `settings/email-templates/+page.svelte` (106-3) ; `payment-batches/+page.svelte` et son test (106-4, 106-6) ; `settings/projects/+page.svelte` et son test (106-5, 106-6) ; `bank-accounts/+page.svelte` (106-7) ; `frontend/src/lib/shared/utils/api-client.ts` (`parseErrorResponse`, 106-6).
- Catalogues i18n des quatre locales, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`).
- **Manuel** (chaque fiche porte sa tâche « manuel ») : manuel d'administration, chapitre du démarrage et de la restauration (106-1) ; chapitre des modèles d'e-mail (106-3, règle R456 du manuel) ; chapitre des paiements (106-4) ; chapitre de la facturation (sous-section « Une facture sur plusieurs pages », règle de la désignation en lignes imprimées, 106-2) ; chapitre des projets (106-5) ; PDF aplatis avant de greper.
- **Recette visuelle** des 106-3 à 106-7 (états touchés, base de démonstration, captures hors dépôt dans `kesh-gate-logs/e106/`) ; recette des **PDF** de la 106-2 et de la 106-8 : épreuve **avant/après** sur des pièces de démonstration (jamais des pièces réelles).

## Migration et contrat de l'API

- **Migration** : aucune. Toute story qui en découvrirait le besoin sort de l'epic.
- **Contrat de l'API** : inchangé pour les 106-3 à 106-8 ; la 106-1 **ajoute** une route de lecture (`GET /api/v1/admin/client-number-issues`, `c`) et fait accepter à l'import un archivé au numéro trop long. **La 106-2 s'apparente à un changement de contrat** : la validation et tout PDF rendu de nouveau **refusent** une désignation de 45 rangées ou plus, que l'ancien code acceptait en la tronquant, **par des codes et messages existants** (aucun code neuf). La fiche **recommande ⚠️**, en une phrase limitée au cas exact ; la décision est à Guy (Q1 de la fiche) : le refus d'un cas jusqu'ici accepté est annoncé ⚠️ en tête des notes de version, `b` si le contrat documenté l'exige. **Conséquence** : si l'Epic 106 sort seul en **v0.27.1**, une `b` ne peut pas porter ce numéro ; la release prendrait alors un autre numéro. Dans la v0.27.0 (déjà `b` par la migration de l'Epic 101), la question ne se pose pas. Signalé à **Q5**.
- **Version** : `c` pour le reste.

## Fonctionnalité

**#1929** (export CSV de l'échéancier selon le tri affiché, P4, S, sans migration) **entre dans l'Epic 105** (story 105-9), qui contient l'Epic 100 dont elle touche la page de l'échéancier : décision de Guy du 2026-12-15 au soir. Elle ne se fait pas ici (branche partie de `main`). **Pour une vraie fonctionnalité**, un epic dédié de la v0.28.0 sera proposé plus tard, hors de ces kickoffs. (#1895 demande un réglage stocké, donc une migration : exclu.)

## Dépendances

- **Dépend de** : rien (partie de `main`), **sauf la 106-10 (#936) qui attend l'entrée de la PR #1997 dans `main`** (`routes/reconciliation.rs`) ; **la 106-8 dépend de la 106-2** (même fichier) ; la 106-6 suit la 106-4 et la 106-5 (mêmes pages).
- **Bloque** : rien.
- **Liens avec d'autres epics** : voir le tableau suivant ; l'Epic 106 **n'attend ni ne retarde** l'Epic 101 ou l'Epic 105.

## Recoupements avec les epics ouverts

Méthode : fichiers des stories croisés avec `git diff --name-only origin/main...origin/epic/101-corrections-0270` (qui contient les Epics 99 et 100) et la liste des fichiers de la PR #1997 (754 fichiers, tête de la PR : `/home/gcorbaz/devel/kesh-gate-logs/e105/pr1997-files.txt`) ; Epics 105, 70, 72 lus aux fichiers d'epic et au tri. **Aucune conduite n'est tranchée ici** ; le second arrivé résout.

| Epic | Fichier commun | Story | Observation |
|---|---|---|---|
| **101** (avec les Epics 99 et 100) | `payment-batches/+page.svelte` et son test, `payment-batch-helpers.ts`, `settings/projects/+page.svelte` et son test, `frontend/tests/e2e/payment-batches.spec.ts` | 106-4, 106-5, 106-6 | **recoupement réel** : l'Epic 101 a remanié ces pages (tableau commun, tri en-têtes, `SortHead`) ; l'Epic 106 part de `main`, avant. Le **second arrivé dans `main` résout**, en gardant les deux intentions ; si l'Epic 106 entre le premier, l'Epic 101 reprend `main` |
| **105** | `payment-batches/+page.svelte` (#906, #950 contre #2130), `bank-accounts/+page.svelte` (#1820 contre #2113) | 106-4, 106-6, 106-7 | **le second arrivé résout** ; l'Epic 105 reprend `main` après la fusion de l'Epic 106 si celui-ci entre le premier |
| **PR #1997** (Beat), relu le 2026-12-16 pour la 106-1 | `crates/kesh-api/src/lib.rs` (bloc compté `admin_routes`, 60 → 70 dans la PR ; 71 avec la 106-1), **`crates/kesh-api/src/routes/mod.rs`**, `crates/kesh-api/tests/admin_pat_denied_e2e.rs` (`ADMIN_COUPLES`), `routes/(app)/+layout.svelte`, **`docs/api-external.md`** (ligne 82 réécrite par la PR), **`carnet-d-adresses.tex`** | 106-1 | conflits mécaniques ; compteurs à recompter après fusion ; qui arrive le premier n'est pas connu ; la 106-1 relit la branche de release avant d'écrire ses renvois ; elle ne touche plus `admin.rs` (handler dans `routes/client_number_issues.rs`) |
| **PR #1997** (Beat) | catalogues i18n, `i18n-keys.test.ts`, chapitres du manuel (administration : `mise-a-jour-de-kesh.tex`, `premier-demarrage.tex`, `securite.tex` ; utilisateur : `facturation.tex`, `factures-fournisseurs-et-paiements.tex`) ; `routes/admin.rs` (hors 106-1 désormais) | 106-2, 106-4 (manuel) | **la PR ne touche ni `kesh-qrbill`, ni `main.rs`, ni `api-client.ts`, ni les pages des 106-3 à 106-7** (lecture de la liste des fichiers) ; conflit mécanique sur les chapitres du manuel, à résoudre à l'intégration |
| **70** (factures récurrentes) | `products/+page.svelte` seulement | — | aucun fichier commun avec les huit stories |
| **72** (comptes clients) | `crates/kesh-api/src/lib.rs`, **`docs/api-external.md`**, **`carnet-d-adresses.tex`** | 106-1 | **rejoué à la fiche le 2026-12-16** : l'Epic 72 ne touche ni le backfill ni `main.rs` ; `lib.rs`, `api-external.md` et `carnet-d-adresses.tex` sont communs (conflit mécanique, second arrivé résout) |
| **Epic 101** (106-1) | `crates/kesh-api/src/lib.rs` (route `accounts/export`, hors `admin_routes`), **`docs/api-external.md`** (ligne 82), `frontend/src/lib/features/contacts/` (`contacts.api.ts`, `contact-conflict.ts`), `contacts/+page.svelte` ; **gardes d'inventaire** `tableaux-inventory.test.ts` et `notice-inventory.test.ts` (listes closes, sans conflit de texte) | 106-1 | **l'Epic 101 entre le premier, la 106-1 résout** : la page de liste neuve emploie `PageHeader`, `ui/table`, `EmptyState` (aucune entrée aux listes closes) ; son bandeau est à la main, sans `Notice` ; l'erreur de chargement de la page passe à `Notice` (entrée à `EMPLOIS`) à l'intégration. Conflits mécaniques sur `api-external.md:82` |
| **Story S-3 de la charte** (`charte-interface-ecarts.md:304`, `Notice` à quatre tons sur les bandeaux du cadre) | bandeaux du cadre | 106-1 | le bandeau neuf des numéros de client s'y ajoute ; **à annoncer à la S-3** (synchro de fin d'epic) |
| **issue P1 #2133** (restauration) | `backfill.rs` | 106-1 | traitée par la 106-1 avec #2049 (archivé trop long sauté) ; aucune autre branche |
| **77** (manuels) | chapitres de la facturation, de la restauration, du dépannage et des paiements, carnet d'adresses | 106-1, 106-2, 106-4 | rejouer le diff à la fiche ; la règle « une règle s'écrit une fois, ailleurs on renvoie » s'applique |
| tous | catalogues i18n, `sprint-status.yaml`, `sitesTotal` | toutes | un bloc chacun ; compteurs à recompter après chaque fusion |

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 106 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #2049 et #2133 (P1, ouverte le 2026-12-16, même story 106-1), #1363, #2090, #906, #1369, #950, #1820, #293 ; puis #936 (P1, après la PR #1997) ; en réserve : #1813, #2091, #1007 ; #1929 est passée à l'Epic 105. **Fichiers et modules** : ci-dessus. **Migration** : aucune. **Release visée** : v0.27.0 (coupure du 19 décembre 2026 à midi) si prêt, sinon la suivante. **Dépendances** : aucune ; liens avec les Epics 101 et 105 (pages communes). **À annoncer** à l'agent du contributeur : le manuel d'administration, `facturation.tex` et `api-external.md` (106-1 ; `admin.rs` n'est plus touché), le bandeau neuf à la S-3 de la charte, le refus neuf d'une désignation de 45 rangées ou plus (106-2, ⚠️ en question), `api-client.ts` (106-6), et les chapitres du manuel communs avec sa PR #1997.

## Liste soumise à l'agent du contributeur

*Texte prêt à envoyer, **à soumettre avant toute fiche** par l'orchestrateur, par courriel. Objet suggéré : « [Kesh synchro] Epic 106 : début — liste à contrôler ». **Réponse en attente.** Rien n'est envoyé par ce fichier.*

> Bonjour,
>
> Kesh ouvre l'Epic 106, « Corrections de bugs » (release visée : la coupure du 19 décembre 2026, sinon la suivante ; aucune migration). Avant de rédiger les fiches, voici ses issues, une par story, et les fichiers qu'elles touchent. Peux-tu nous dire si l'une d'elles recoupe tes Epics 81 à 88, et laquelle devrait attendre ou passer après ton entrée dans `main` ?
>
> 1. #2049 (et #2133, P1, traitée avec elle : un contact archivé à numéro trop long fait refuser une sauvegarde) : Kesh refuse de démarrer quand des numéros de client sont en collision ou trop longs. Fichiers : `crates/kesh-api/src/main.rs`, `crates/kesh-api/src/routes/client_number_issues.rs` (neuf), `routes/mod.rs`, `lib.rs`, `crates/kesh-db/src/backfill.rs`, le manuel d'administration, `docs/api-external.md` ; `routes/admin.rs` n'est plus touché.
> 2. #1363 : la désignation d'une ligne de facture est coupée à 44 caractères dans le PDF ; elle s'imprimera entière, sur plusieurs lignes (les factures déjà figées gardent leur PDF). Seule une désignation de 45 lignes imprimées ou plus sera refusée, par les messages existants ; l'annonce ⚠️ de ce refus est en question à Guy. Fichiers : `crates/kesh-qrbill/src/pdf.rs` (un seul module de production), `types.rs` en doc-comment, tests de `kesh-qrbill` et `kesh-api`.
> 3. #2090 : modèles d'e-mail, « Restaurer le défaut » sans effet sur un niveau hérité. Fichier : la page `settings/email-templates`.
> 4. #906 : la liste des lots de paiement ne lit que les cent premiers. Fichier : `payment-batches/+page.svelte`.
> 5. #1369 : comptes analytiques, le second clic reboucle après un conflit (409). Fichier : `settings/projects/+page.svelte`.
> 6. #950 : une date refusée s'affiche « Erreur serveur (422) » (projets, lots de paiement). Fichiers : `frontend/src/lib/shared/utils/api-client.ts` et ces deux pages.
> 7. #1820 : comptes bancaires, pas de relecture après un conflit « compte clos » à l'archivage. Fichier : `bank-accounts/+page.svelte`.
> 8. #293 : un schéma de numérotation long déborde du bloc de métadonnées du PDF. Fichier : `crates/kesh-qrbill/src/pdf.rs` (après le point 2).
>
> **Ce que nous avons relevé dans ta PR #1997**, lue sur sa tête : elle touche `crates/kesh-api/src/routes/admin.rs`, les catalogues i18n et plusieurs chapitres du manuel (facturation, factures fournisseurs, administration) ; elle ne touche ni `kesh-qrbill`, ni `main.rs`, ni `api-client.ts`, ni les pages des points 3 à 7.
>
> **Trois questions** : (a) l'une de ces issues recoupe-t-elle un de tes epics (82 à 88) au-delà des fichiers cités ? (b) Prévois-tu de modifier le démarrage (`main.rs`, le backfill des numéros de client) ou le rendu PDF des factures dans tes Epics 84 à 88 ? (c) Quand ta PR #1997 entre-t-elle dans `main`, d'après ce que tu sais aujourd'hui ?
>
> Merci. Nous ne tranchons rien à ta place : si l'une de ces issues te gêne, dis-le et le Project Lead arbitrera.

## Décompte des issues

- **Au kickoff (2026-12-15, commandes du CLAUDE.md)** : **338 bugs ouverts** (`bug` ou `known-failure`) et **909 issues ouvertes** (toutes).
- **Au tag précédent v0.26.1** (tag du 2026-12-12, commit daté du 2026-12-12T10:47:58+01:00), reconstitué depuis `createdAt` et `closedAt` (`gh issue list --state all --limit 2000`, lecture) : **867 issues ouvertes**, dont **305 bugs**. Périmètre : issues créées au plus tard à cette date et non closes à cette date ; les étiquettes lues sont celles d'aujourd'hui.
- **Objectif** : **moins d'issues ouvertes au tag de la release qu'à v0.26.1** (867), objectif et non barrière. **Objectif de bugs de l'epic : neuf de moins** (#2049, #1363, #2090, #906, #1369, #950, #1820, #293, et **#2133**, bug P1 ouvert le 2026-12-16 après le kickoff, que la 106-1 ferme avec #2049 ; il s'ajoute aux 338 du kickoff, la baisse nette se recompte à la clôture), à recompter à la clôture selon l'étiquette `bug` de chacune (non vérifiée ici) ; la story de solde ajoute au plus deux issues traitées.
- **Issues à fermer à la release qui fusionne les Epics 99, 100 et 101** (preuve au code de la release, non avant) : #1370, #1984, #1985, #2056, #2060 à #2062, #1975, #1976 (corrigées en branche, voir le tri) ; #1371 (Epic 70) et #2076 (Epic 72) à la release de leur epic. **Aucune n'est corrigée dans `main`** : elles ne comptent pas dans l'objectif de cet epic.
- Comptes à refaire à la clôture et à la rétrospective, depuis `gh`, avec leur périmètre (de l'ouverture au tag de la release qui porte l'epic).

## Décisions du Project Lead (2026-12-15)

Les trois premières questions du tri sont **tranchées** (voir aussi l'en-tête de l'epic) :

- **Q1 (#2049)** : « ok » à la recommandation : **démarrer en signalant** les fiches fautives à l'administrateur, sans sortie au démarrage. Le contrôle avant restauration n'est pas retenu. Chemin qui protège la disponibilité : à coder.
- **Q2 (#2090)** : « ok » : **bouton désactivé** sur un niveau hérité, mention « reprend le modèle générique ». #2091 (même écran) et #2096 (texte du dialogue) restent hors de la story.
- **Q3 (#936)** : « ok » : **P1** selon la règle « exposé à Internet » ; story **106-10**, après la fusion de la PR #1997.
- **Q4 (#1929)** : « ok » : **Epic 105**, story 105-9.

## Question restante

- **Q5. Classement de la 106-2 et numéro de release.** Le refus d'une désignation de 45 rangées ou plus (#1363), par des codes existants, s'annonce-t-il ⚠️ (`b`) ou reste-t-il un simple « Changed » (`c`) ? (c'est la Q1 de la fiche 106-2) *Recommandation* : le lire à la fiche, puis, si `b`, faire entrer l'epic dans la **v0.27.0** (déjà `b`) plutôt qu'en v0.27.1.
- **Note #1164** (Ctrl+S annoncé, sans effet) : promesse fausse du manuel, **se retire sans issue** (règle du 2026-12-05) à l'epic de nettoyage ; coder le raccourci est une décision de Guy (non proposée).

## Change Log

- 2026-12-15 — Kickoff rédigé (Sonnet 5.5, décision de Guy du 2026-12-15) ; sprint-status : bloc `epic-106`, neuf stories en `backlog` ; décompte : 338 bugs, 909 issues ouvertes (kickoff), 867 issues et 305 bugs à v0.26.1.
- 2026-12-15 (soir) — Décisions de Guy intégrées : #2049 (démarrer en signalant), #2090 (bouton désactivé), #936 en P1 (story 106-10 après la PR #1997, hors du compte des huit), #1929 passée à l'Epic 105 ; les questions Q1 à Q4 deviennent décisions.
