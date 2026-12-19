# Story 110-9 : outillage et documentation (lot sans risque)

Status: drafted

*Fiche rédigée le 2026-12-19 (Sonnet 5.5), workflow `bmad-create-story`, sur `epic/110-corrections-0271` (tête `269f8548c`, arbre propre). Étape 0 faite : les cinq issues et leurs commentaires relus (`gh api`, lecture seule), chaque symptôme cherché au code de la branche, aux manuels (sources `.tex`) et au guide de l'API. Rien n'a été compilé ni exécuté pour cette fiche : aucune des mutations ci-dessous n'a encore été vue rouge. Lot **sans risque** (§ *Cadence*) : **aucun code de production, aucune migration, aucun changement de contrat de l'API** ; tests E2E, workflows de CI, manuels, guide de l'API. Une issue qui révélerait en cours de route un vrai défaut sort du lot et suit son propre chemin.*

## Story

En tant que mainteneur de Kesh,
je veux que les contrôles E2E « aucun message » (dix sites, § 1) rougissent quand un message paraît, que les deux workflows restés sur Ubuntu 24.04 passent à 26.04, et que le manuel d'administration et le guide de l'API disent vrai (installation depuis les sources, geste de mise à jour d'une image fixée, sens de « soldée » dans les refus),
afin qu'aucun test ne passe au vert sans rien prouver, que la CI ne tombe pas le jour où GitHub retire 24.04, et qu'un administrateur qui lit le manuel sache faire.

## Ce qui se lit au code (`269f8548c`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1989** | P3 | **Dix** sites au lieu de six (les numéros de l'issue ont dérivé, et quatre sites de même forme se sont ajoutés, dont un par variable) : voir § 1. | **retenue** (E2E seulement) |
| **#1966** | P3 | `release.yml:18` et `codeql.yml:20` sur `ubuntu-24.04` ; `ci.yml` sur `ubuntu-26.04` aux six jobs. L'étiquette **existe** (établi, § 2). | **retenue**, avec l'essai sans tag du § 2 (décision de l'orchestrateur D2) |
| **#1907** | P3 | Le manuel dit « Ce manuel n'en décrit pas la procédure » (`installation.tex:33`, règle R066) ; le README dit « pas encore documentée » (`README.md:128`). La procédure est à écrire, et **un piège** (mold) la conditionne : voir § 3. | **retenue**, bornée par la décision de l'orchestrateur D1 |
| **#1908** | P3 | **En partie faite** : `installation.tex:112-140` (§ *Fixer la version de l'image*, story 77-17) dit le geste. Reste `mise-a-jour-de-kesh.tex:36-41` (procédure standard : étape 4 « Tirer la nouvelle image »), qui ne dit rien du numéro à changer. | **retenue** pour le chapitre Mise à jour |
| **#1275** | P3 | Quatre sites vivants (manuel utilisateur `reconciliation-bancaire.tex:241` et `:362` ; guide de l'API `docs/api-external.md:1046` et `:3536`) : voir § 5. Les numéros de l'issue (`user-manual.tex` ~3577, ~3666, ~4250 ; `api-external.md` ~618, ~1251) ont dérivé. | **retenue** |

## § 1 — #1989 : six contrôles « aucun message » qui passent avec un message

**La preuve.** `expect(page.locator('[data-sonner-toast]')).toHaveCount(0)` réessaie jusqu'au délai de l'assertion (5 s par défaut) : un toast qui paraît puis disparaît avant ce délai le satisfait. Les durées au code (`frontend/src/lib/shared/utils/notify.ts:47-50, :101, :142-160`) : succès et information **4 s**, avertissement 6 s, **erreur sans fin depuis la 98-7** (#1893 : `duration: Infinity`). Le défaut est donc réel pour un **succès ou une information parasites** (4 s < 5 s) et pour un avertissement qui se ferait fermer ; il ne l'est plus pour une erreur, que le toast durable fait rougir. Le texte de l'issue (« un message d'erreur qui disparaît après quatre secondes ») est périmé sur ce point : on ne le réécrit pas, on le dit au Change Log. Le modèle juste existe : `company-name-header.spec.ts:178-196` (#1588).

**Les sites, inventaire clos** (`grep -rn "data-sonner-toast" frontend/tests/e2e | grep toHaveCount`, lignes de `269f8548c`) :

| # | Site | Ligne de l'issue | Événement qui précède |
|---|---|---|---|
| 1 | `date-filtre-frappe.spec.ts:109` | `:110` | requête attendue absente (`waitForTimeout(400)`, `envoyees` vide), ligne visible |
| 2 | `date-filtre-frappe.spec.ts:119` | `:120` | `expect.poll(() => envoyees).toContain(f.attendueFinale)`, ligne visible |
| 3 | `date-filtre-frappe.spec.ts:167` | — (même forme, test des factures) | `waitForTimeout(400)`, ligne visible |
| 4 | `date-filtre-frappe.spec.ts:174` | — | `expect.poll(...).toContain(f.iso)`, ligne visible |
| 5 | `fx-entries.spec.ts:643` | `:574` | avis `conversion-unknown-outcome` visible, champs inactifs |
| 6 | `invoice-create-unknown-outcome.spec.ts:112` | `:112` | avis `invoice-unknown-outcome` visible |
| 7 | `journal-entry-unknown-outcome.spec.ts:125` | `:125` | avis `journal-entry-unknown-outcome` visible |
| 8 | `supplier-invoice-unknown-outcome.spec.ts:315` | `:315` | toast `success` visible (le `warning` s'attend à ne pas paraître) ; **typé** `[data-type="warning"]` |
| 9 | `email-templates.spec.ts:280` | — | toast `success` visible ; **typé** `[data-type="error"]` (durable : sûr par construction, converti pour que la garde n'ait aucune exception) |

Les sites 3, 4 et 9 ne sont pas dans l'issue : même défaut, même forme, mêmes fichiers, aucune décision de produit : ils entrent dans le lot (règle des LOW du lot, § *Priorités des défauts*) ; l'issue ne se ferme qu'avec ce tableau.

**Le correctif.**

1. Un helper unique `aucunToast(page, type?)` dans un fichier neuf `frontend/tests/e2e/helpers/toasts.ts` (DRY ; `helpers/` existe) : deux `requestAnimationFrame` (le toast d'un événement déjà vu est rendu), puis **une lecture unique** `expect(await page.locator(sélecteur).count(), message).toBe(0)`, où le sélecteur est `[data-sonner-toast]` ou `[data-sonner-toast][data-type="<type>"]` (sélecteur **sans libellé traduit**, KF-043). Même schéma que `company-name-header.spec.ts:187-196`, factorisé ; ce site-là peut l'employer aussi (facultatif, hors des neuf).
2. Les neuf sites appellent le helper, **après** l'événement du tableau (jamais seul : un compte à zéro sans attente est vrai pendant la lecture, c'est la leçon de #1588). Le site 8 passe `'warning'`, le site 9 `'error'`.
3. **Une garde** pour que la forme ne revienne pas : G3 dans `frontend/src/lib/shared/gardes-assertions.test.ts` (qui parcourt déjà `tests/e2e`, G1 et G2) : aucun spec E2E ne contient `toHaveCount(0)` sur un locator `[data-sonner-toast…]`. Sondes positives écrites par code comme celles de G1/G2 : la forme nue, la forme typée `[data-type="warning"]`, la forme sur plusieurs lignes ; sondes négatives : `count()).toBe(0)` et `toHaveCount(1)` passent. **Angle mort assumé** (un cas rare, rien de codé) : un locator construit par variable ou par `getByRole('status')`.

**Le contrôle qui prouve (une mutation par site, et la preuve que l'ancienne forme ne la voit pas).**

- **M0, avant le correctif** : à chacun des neuf sites, poser avant l'ancienne assertion un toast **passager** :
  `await page.evaluate((t) => { const e = document.createElement('li'); e.setAttribute('data-sonner-toast', ''); if (t) e.setAttribute('data-type', t); document.body.append(e); setTimeout(() => e.remove(), 2000); }, type)`
  (le `type` vaut `undefined`, `'warning'` ou `'error'` selon le site). Attendu : les **neuf passent** (l'ancienne forme est aveugle : c'est le défaut même, vu).
- **M1, après le correctif** : la même injection posée **dans le helper**, avant ses deux images (un seul endroit, neuf sites, DRY). Attendu : **neuf échecs, sur la ligne de chaque site** (les lignes d'échec se relèvent une à une : un échec ailleurs que sur l'appel du helper ne compte pas), et pas un de plus.
- **M2, sonde positive** : sans l'injection, les sept fichiers sont verts (hors échecs attendus de `docs/testing.md` § *Les échecs attendus*, jugés fichier par fichier ; **`invoice-create-unknown-outcome.spec.ts` est à rejouer sur `main` avant de classer un rouge**, § *E2E*).
- **M3, garde G3** : remettre l'ancienne forme à un seul site : `npm run test:unit` rougit en nommant le fichier ; la restaurer. Mutations retirées par `git checkout -- <fichiers>` puis `touch` des fichiers restaurés avant tout relevé.

## § 2 — #1966 : `release.yml` et `codeql.yml` sur Ubuntu 26.04

**Établi, non supposé.** L'image `ubuntu-26.04` existe pour GitHub Actions : les six jobs de `ci.yml` (`:31, :57, :94, :331, :377, :475`) l'emploient, et un run de `main` (`gh api repos/guycorbaz/kesh/actions/runs/50434022357/jobs`, relevé du 2026-12-19) rend `labels: ["ubuntu-26.04"]` pour *Audit*, *Filtre*, *Docker build (sanity)*, *Frontend* et *E2E smoke*, tous au vert ; la PR #1957 (story 94-7) l'a fait passer à CI verte. Les deux autres workflows : `grep -rn "runs-on" .github/workflows` → `release.yml:18` et `codeql.yml:20` sur `ubuntu-24.04`, `deploy-pages.yml:28` sur `ubuntu-latest` (**hors lot** : l'issue ne le demande pas).

**Le correctif.**

- `codeql.yml:20` : `ubuntu-26.04`. Aucune étape ne dépend de l'image (`github/codeql-action` v3, trois langages, `build-mode: none`).
- `release.yml:18` : `ubuntu-26.04`. Deux dépendances de l'image, relues : (a) l'étape *Wait for MariaDB* (`:83-91`) installe `mariadb-client` par `apt` puis boucle sur `mysqladmin ping -h 127.0.0.1 -P 3306 -uroot -pkesh_root --silent` : le client de 26.04 **exige TLS** alors que le service `mariadb:10.11` n'en sert pas (`docs/ci.md:12`, vérité de `ci.yml:295, :301, :312`) ; ajouter `--skip-ssl` à ce `mysqladmin ping` (le client est celui de MariaDB, installé juste avant, donc l'option existe ; ce n'est pas le client MySQL 8.4 qui la refuse) ; (b) le smoke (`docker run --network=host`, `curl` sur `127.0.0.1`) n'emploie rien de propre à l'image.
- `docs/ci.md:12` : la phrase « `release.yml` et `codeql.yml` restent sur `ubuntu-24.04` » et celle du `mysqladmin ping` sans `--skip-ssl` se réécrivent (une règle change : on la réécrit, sans annotation). Greper `24.04` et `ubuntu-24` sur tout le dépôt (le jeton `ubuntu24.04-x64` de Playwright **n'est pas** une étiquette de runner : il reste, `ci.yml:586, :592`, `docs/testing.md:228, :410`).
- Garde (une ligne, facultative mais recommandée) : `scripts/tests/ci-seuls-artefacts.test.sh` garde déjà `ci.yml` à une seule valeur de `runs-on` ; y ajouter l'exigence que `release.yml` et `codeql.yml` portent la même valeur que `ci.yml`, avec sa mutation (remettre `ubuntu-24.04` à l'un : la garde rougit en le nommant).

**Le contrôle sans tag.** `release.yml` ne se déclenche que sur un tag `v*.*.*` : on ne le teste donc pas à la release.
1. Statique : `grep -rn "ubuntu-24.04" .github/workflows` ne rend rien ; `actionlint` s'il est installé (sinon dire qu'il ne l'est pas), sinon `python3 -I -c "import yaml,sys; yaml.safe_load(open(f))"` sur les deux fichiers.
2. **Rejeu sur une branche jetable** (le dev prépare, l'orchestrateur pousse : `gh` et `git push` ne sont pas à la fiche) : un workflow d'essai `.github/workflows/essai-release-26.yml`, **jamais commité sur `epic/110-…`**, déclenché par `push` sur une branche `essai/110-9-release`, qui reprend **la tête** de `release.yml` (`runs-on: ubuntu-26.04`, le service `mariadb:10.11` avec ses `options` de santé, l'étape *Wait for MariaDB* modifiée) et s'arrête avant tout `docker login` et tout `push`. Le service tire son image avec `credentials` (secrets Docker Hub) : sur une branche du dépôt (non un fork) les secrets existent ; sinon retirer `credentials` dans l'essai. Attendu : « MariaDB ready ». **Contre-épreuve** (prouve que l'essai peut échouer) : le même essai **sans** `--skip-ssl` ; s'il passe aussi, écrire que l'option n'est pas nécessaire, la **garder** (inoffensive) et corriger la raison au Change Log. Branche et workflow d'essai supprimés ensuite (suppression distante : demande à l'orchestrateur).
3. `codeql.yml` : `workflow_dispatch` existe (`codeql.yml:11`) : lancer l'analyse sur la branche (`gh workflow run codeql.yml --ref <branche>`, écriture : orchestrateur) ; attendu : les trois langages verts.
4. **Retour à portée de main** : le correctif de `release.yml` tient en **deux lignes** (`runs-on` et `--skip-ssl`) ; la procédure de repli, écrite aux Notes de version internes : « si `Build, smoke-test & push Docker image` rougit à l'étape *Wait for MariaDB* à la v0.27.1, remettre `ubuntu-24.04` et rejouer le tag ». Une étape qui échoue ici arrive **avant** `docker push` : aucune image publiée, rien d'irréversible.

## § 3 — #1907 : installer Kesh depuis les sources (manuel d'administration)

**Vérifié au dépôt** (chaque ligne se relit à l'implémentation, avec ce qui reste à *éprouver*) :

| Sujet | Ce que dit le code | Source |
|---|---|---|
| Chaîne Rust | version **fixée** par `rust-toolchain.toml` (`1.97.1`) ; rustup l'installe d'office | `rust-toolchain.toml` |
| Node | `>=20` (`package.json`), `22` à la CI et au Dockerfile | `frontend/package.json:6-8`, `Dockerfile:20` |
| Frontend | `npm ci` puis `npm run build` → `frontend/build` (adaptateur statique, `index.html` de repli) | `frontend/svelte.config.js`, `Dockerfile:21-26` |
| Binaire | `cargo build --release -p kesh-api` → `target/release/kesh-api` | `Dockerfile:12` |
| Service du frontend | le binaire sert `frontend/build` lui-même : `KESH_STATIC_DIR`, défaut `frontend/build` **relatif au dossier courant** | `main.rs:364-365` |
| Textes | `KESH_LOCALES_DIR`, défaut `crates/kesh-i18n/locales` si ce dossier existe **dans le dossier courant**, sinon `locales` | `main.rs:335-345` |
| Base | MariaDB **10.11 ou plus récente** (10.7 au minimum) ; jeu `utf8mb4`, collation `utf8mb4_unicode_ci` ; un compte avec **tous les droits** sur sa base ; **les migrations se jouent au démarrage** (`MIGRATOR.run`) ; aucun outil externe (`mariadb-dump`) n'est appelé | `README.md:136`, `docker-compose.yml:36-37`, `main.rs:237`, `grep Command::new` vide |
| Variables obligatoires | `DATABASE_URL` ; `KESH_JWT_SECRET` (≥ 32 octets, ni gabarit ni `change-me…`) | `config.rs:639-640, :715-716` |
| **Port** | `KESH_PORT` défaut **80** ; hôte défaut `127.0.0.1` : un port < 1024 exige des droits (`.env.example:82-91`) → poser `KESH_PORT=8080` | `config.rs:648-669` |
| **Dossiers inscriptibles** | `KESH_ADMIN_BACKUP_DIR` (défaut `/data/backup`), `KESH_DOCUMENTS_DIR` (défaut `/data/documents`), `KESH_INBOX_DIR` (défaut `/data/inbox`) : hors Docker, **trois** défauts qu'un utilisateur ordinaire ne peut pas créer ; les deux derniers sont créés au besoin (`create_dir_all`), le premier doit être inscriptible, sans quoi les sauvegardes échouent | `config.rs:1006-1022`, `document_storage.rs:385`, `inbox_import.rs:357` |
| Cookie | `KESH_COOKIE_SECURE` défaut `true` : en HTTP simple, connexion impossible (renvoi aux § existants) | `docker-compose.yml:81-85` |
| `.env` | lu **au démarrage** par `dotenvy` dans le dossier courant | `main.rs:60` |
| pdfium | `libpdfium.so` n'est lié qu'**à l'appel** (`bind_to_system_library`) : son absence ne bloque pas le démarrage et fait échouer le décodage QR d'un PDF ; l'image Docker l'installe, pas le binaire seul | `qr_decode.rs:350-352`, `Dockerfile:36-48` |
| **Piège mold** | `.cargo/config.toml` impose `-fuse-ld=mold` : **un clone qui lance `cargo build` sans `mold` (et gcc ≥ 12.1) échoue à l'édition de liens**. Le Dockerfile n'est pas touché (il ne copie pas `.cargo/`), la CI installe mold. Le README « depuis les sources » (`:154-174`) ne le dit pas non plus. | `.cargo/config.toml:36-37`, `Dockerfile:10` |

**Le correctif.**

1. **Une sous-section neuve** au chapitre Installation (`installation.tex`), `\label{sec:installer-sources}`, **placée après** `sec:synology-proxy` (dernière sous-section du chapitre), pour que Docker reste présenté en premier (décision du Project Lead du 2026-12-04, reprise dans l'issue). Forme du guide de rédaction (`docs/manual/guide-de-redaction.md` : phrase ≤ 25 mots, étape ≤ 20 mots, paragraphe ≤ 5 phrases, une action par étape, impératif) : `\keshconcept` (Docker reste la voie simple ; celle-ci est possible, pour qui sait compiler ; ce qu'elle demande), `\keshmiseenoeuvre` (`keshetapes` : 1 prérequis et leurs commandes de contrôle ; 2 la base et son compte ; 3 le frontend ; 4 le binaire ; 5 le `.env` minimal ; 6 le démarrage depuis le dossier du clone ; 7 `/health` et l'écran `/setup`), `\keshregles` (les variables propres à cette voie, **sans recopier** `sec:env-vars` : renvoi ; le piège mold et son remède ; pdfium ; le port ; les trois dossiers ; HTTPS = les § existants ; ce qui n'est pas fourni : service système, rotation des journaux, sauvegarde de la base à votre charge → `sec:script-sauvegarde`).
2. **Le remède de mold, à choisir à l'éprouvée** : (a) installer `mold` ; ou (b) `cargo build --release -p kesh-api --config 'target.x86_64-unknown-linux-gnu.rustflags=[]'` ; ou (c) `RUSTFLAGS=''`. **Aucune des trois n'est établie ici** (rien n'a été compilé) : le dev éprouve (b) et (c) sur une machine sans `mold` ; la procédure écrite au manuel est celle qui **a marché**, jamais celle supposée. Écrire aussi si la variable vide est lue ou non par cargo.
3. **La mise à jour depuis les sources** (une phrase et trois commandes : `git fetch --tags`, `git checkout vX.Y.Z`, reconstruire le frontend et le binaire, relancer) **avec** la règle des migrations (sauvegarde complète d'abord, `sec:mise-a-jour`) : écrite **seulement si le dev l'a rejouée** (étape 5 du contrôle) ; sinon, écrire « la mise à jour depuis les sources n'est pas décrite » : le manuel ne promet que ce qui a tourné.
4. Les phrases qui se contredisent changent **dans la même PR** : `installation.tex:33` (règle R066, « Ce manuel n'en décrit pas la procédure » → renvoi à la sous-section) ; `prerequis-systeme.tex` § *Logiciels requis* (« Kesh fonctionne dans un conteneur Docker » : une phrase de renvoi, la liste des prérequis reste à un seul endroit, la sous-section) ; `README.md:128` (« pas encore documentée » → renvoi au manuel, **tag de la release** pour les URL, garde G19) ; grep `sans Docker|depuis les sources|pas encore document` sur tout le dépôt (manuels, README, `website/`, `docs/`). `website/installer.html` dit seulement que Kesh « s'installe avec Docker » : exact, laissé.
5. Une ligne au manuel pour chaque règle visible nouvelle (§ *Tâches*, « manuel »).

**Le contrôle qui prouve.** La procédure **se rejoue à la lettre**, sur une installation **jetable** (jamais le NAS, jamais `~/kesh/`) : un conteneur `rust:1.97-bookworm` neuf **sans `mold`** pour l'épreuve du piège (le clone y est copié avec son `.cargo/` ; `docker` est permis au dev, pas à ce brouillon), une base `kesh_<clé>` sur la MariaDB de dev (§ *Base de dev jetable*, `docs/testing.md`) pour la base. Preuves, journaux dans `kesh-gate-logs/e110-9/` : `cargo build` **échoue** sans le remède, **réussit** avec ; `/health` rend 200 ; l'écran `/setup` s'ouvre ; une sauvegarde `.keshbackup` s'écrit dans le dossier posé ; **un redémarrage** garde la base ; sans `KESH_ADMIN_BACKUP_DIR`, le refus annoncé est bien celui que le manuel nomme. Chaque rouge exigé est vu rouge **avant** le remède : sinon la procédure n'a rien prouvé.

## § 4 — #1908 : le geste de mise à jour quand l'image est fixée

**État.** Le chapitre Installation est fait (`installation.tex:112-140`, `refs #1908`). Reste le chapitre **Mise à jour** : `mise-a-jour-de-kesh.tex:41` (« **Tirer la nouvelle image** : `docker compose pull kesh-api` »). Avec une image fixée à `X.Y.Z`, `docker compose pull` ne tire **rien de neuf** : un administrateur croit avoir mis à jour. Le README (`:112`) le dit déjà.

**Le correctif** (une règle s'écrit **une fois**, au § *Fixer la version de l'image* ; ici un renvoi) : dans la procédure standard (`enumerate`, étapes 3 à 5), insérer **avant** « Tirer la nouvelle image » une étape : « Si l'image est fixée à un numéro (\S\ref{sec:fixer-version}), remplacez-le par celui de la nouvelle version, sans le \texttt{v}. Avec \texttt{latest}, passez à l'étape suivante. » Une étape = une action. Ne pas recopier l'exemple `image: gcorbaz/kesh:X.Y.Z`. Vérifier le renvoi dans l'autre sens : `installation.tex:142` renvoie déjà à `sec:mise-a-jour`. **Même grep, même patch** : `mise-a-jour-de-kesh.tex:~924` (« Editer docker-compose.yml : image: gcorbaz/kesh:0.1.0 », le retour en arrière) dit déjà le geste ; `grep -rn "compose pull" docs/manual/fr` relève les autres sites (une seule occurrence hors règle : `installation.tex:138`, juste).

**Le contrôle qui prouve.** `pdftotext` aplati du manuel d'administration **régénéré hors dépôt** (§ *Contrôles*) : la phrase de l'étape est présente, **avant** « Tirer la nouvelle image », une seule fois. Sans le correctif la sonde ne trouve rien (à vérifier d'abord sur le PDF du dépôt, **rouge avant**). La rédaction passe aussi le guide de rédaction (mots par phrase et par étape, comptés).

## § 5 — #1275 : « soldée » ambigu dans les refus du dé-rapprochement groupé

**La preuve.** Le manuel emploie « soldée » au sens de **payée** (« la facture est soldée » au sens d'une facture réglée : `reconciliation-bancaire.tex:108, :218`, `facturation.tex:944-957`). Dans une liste de **refus** d'annulation, « soldée » désigne autre chose : un **reste soldé** (`SettlementCancelHit`, `group_cancel_blocker`, `grouped_settlements.rs:1841-1893` ; la table des refus du règlement dit déjà « un reste soldé », `facturation.tex:932`, règle R313). Une facture réglée en groupe est toujours payée : lue comme « payée », la phrase refuserait **toujours**. Les messages à l'écran ne disent pas « soldée » (grep sur les quatre catalogues et le frontend : seuls des textes sur la facture réglée).

**Les quatre sites** (inventaire clos : `grep -rn "créditée,\? soldée\|créditée ou soldée" docs/` ; `comptabilite-analytique.tex`, qui renvoie au § sans lister les refus, n'en porte pas) :

| Site | Texte actuel | Texte visé |
|---|---|---|
| `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:241` (*Limites*) | « facture créditée ou soldée » | « facture créditée ou dont le reste a été soldé » |
| `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:362` | « créditée, soldée, ou lettrage figé » | « créditée, dont le reste a été soldé, ou lettrage figé » |
| `docs/api-external.md:1046` (`reassign-project`) | « une des factures du groupe créditée ou soldée » | « … créditée ou dont le reste a été soldé » |
| `docs/api-external.md:3536` (ligne `PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`) | « facture du groupe créditée ou soldée… » | « … créditée ou dont le reste a été soldé… » |

Formule alignée sur le manuel (`facturation.tex:932`, « un reste soldé », et le bouton *Solder le reste*) ; une phrase de la liste du § 362 garde ses 25 mots. **Pas de phrase de définition nouvelle** : la règle (« un reste soldé ») est déjà écrite au chapitre Facturation, ici on ne fait que ne plus employer un mot ambigu. Les traductions DE, IT et EN du manuel viendront plus tard : rien à y faire (`docs/manual/de/` ne porte que son `README.md` ; EN : brochure et fiche technique, sans ce texte, grep vide).

**Le contrôle qui prouve.** (a) `grep -rn "créditée,\? soldée\|créditée ou soldée" docs/ README.md` rend **quatre lignes avant**, **zéro après** (la sonde positive est l'état avant : la commande est jouée avant d'éditer) ; (b) `grep -c "dont le reste a été soldé" ` rend 2 au manuel et 2 au guide ; (c) `pdftotext docs/manual/fr/user-manual.pdf` **régénéré hors dépôt** et aplati : les deux phrases du manuel se lisent, l'ancienne a disparu. Aucun test automatique n'est ajouté (une garde de texte pour une formule : cas rare, § *Les cas rares s'écrivent*).

## Critères d'acceptation

1. **AC1 (#1989)** : les neuf sites de § 1 emploient le helper `aucunToast` après leur événement ; aucun `toHaveCount(0)` ne subsiste sur un `[data-sonner-toast…]` dans `frontend/tests/e2e` ; la garde G3 le dit, avec ses sondes positives et négatives.
2. **AC2 (#1989)** : M0 voit les neuf tests **verts** avec l'injection (ancienne forme aveugle), M1 les voit **rouges** chacun à la ligne de son site, M2 verts sans injection, M3 rouge à la garde ; journaux dans `kesh-gate-logs/e110-9/`.
3. **AC3 (#1966)** : `release.yml` et `codeql.yml` sur `ubuntu-26.04` ; `--skip-ssl` au `mysqladmin ping` de `release.yml` ; `docs/ci.md` réécrit ; `grep -rn "ubuntu-24.04" .github/workflows docs` vide ; l'essai du § 2 (2) a donné « MariaDB ready » **et** sa contre-épreuve est écrite au Change Log.
4. **AC4 (#1966)** : l'analyse CodeQL lancée à la main sur la branche est verte pour les trois langages, ou la sortie de `codeql.yml` est consignée avec sa cause.
5. **AC5 (#1907)** : la sous-section `sec:installer-sources` existe, a été **rejouée à la lettre** sur une installation jetable (preuves du § 3), dit le piège mold avec le remède éprouvé, les trois dossiers, le port, pdfium ; `installation.tex:33`, `prerequis-systeme.tex` et `README.md:128` ne se contredisent plus ; la mise à jour depuis les sources est écrite **ou** déclarée non décrite, selon ce qui a tourné.
6. **AC6 (#1908)** : l'étape du § 4 figure avant « Tirer la nouvelle image » ; le renvoi à `sec:fixer-version` se résout (aucun `undefined reference` au `.log` de la compilation hors dépôt) ; rien n'est recopié de l'installation.
7. **AC7 (#1275)** : les quatre sites du § 5 sont corrigés ; les greps (a) et (b) sont à leur valeur attendue ; la sonde (c) du PDF le confirme.
8. **AC8** : aucun PDF commité ; `git status --porcelain` après chaque compilation de manuel ne nomme aucun `.pdf` ; aucun fichier de production touché (`git diff --stat origin/main...` ne nomme que `frontend/tests/e2e/`, `frontend/src/lib/shared/gardes-assertions.test.ts`, `.github/workflows/`, `scripts/tests/ci-seuls-artefacts.test.sh` si la garde est retenue, `docs/`, `README.md` et la fiche).

## Tâches

- [ ] **0. Étape 0** : rejouer les greps de § 1 (neuf sites), § 2 (`runs-on`), § 3 (« sans Docker »), § 4 (`compose pull`), § 5 (« soldée ») ; ils doivent redonner les tableaux ci-dessus ; sinon, corriger la fiche (Change Log) avant d'écrire.
- [ ] **1. #1989** : helper `tests/e2e/helpers/toasts.ts` ; les neuf sites ; M0 **avant** de toucher (neuf verts avec injection) puis M1, M2 ; garde G3 et ses sondes ; M3. Ne pas oublier que **l'attente précède le compte** à chaque site.
- [ ] **2. #1966** : les deux `runs-on`, `--skip-ssl`, `docs/ci.md`, garde (facultative) ; essai sur branche jetable avec sa contre-épreuve ; lancement manuel de `codeql.yml` ; la procédure de repli écrite au Dev Agent Record. **Si l'essai ne peut pas se jouer** (pas de branche d'essai accordée), **`release.yml` sort du lot** : dire pourquoi, laisser `codeql.yml` seul, et l'issue reste ouverte pour `release.yml` (Q2).
- [ ] **3. #1907** : éprouver le remède de mold (sans `mold`), puis rédiger, puis **rejouer le texte** sur l'installation jetable ; corrections de `installation.tex:33`, `prerequis-systeme.tex`, `README.md:128`.
- [ ] **4. #1908** : l'étape de `mise-a-jour-de-kesh.tex`.
- [ ] **5. #1275** : les quatre sites ; greps (a) (b).
- [ ] **6. Manuel (règle « toute règle visible s'écrit au manuel »)** : chaque règle nouvelle est au manuel, **une fois** (`docs/manual/guide-de-redaction.md`), les autres sites renvoient : (i) installation depuis les sources possible, Docker d'abord, prérequis et ordre ; (ii) le piège de l'éditeur de liens et son remède ; (iii) `KESH_PORT` < 1024, `KESH_ADMIN_BACKUP_DIR` inscriptible, et les refus qui en découlent ; (iv) pdfium absent : ce qui échoue ; (v) mise à jour d'une image fixée : changer le numéro d'abord ; (vi) « reste soldé » dans les refus. Le manuel décrit la **dernière version** : **aucune** mention « depuis la version X » ; l'historique va à l'annexe (une ligne, à la release, par l'intégration, jamais dans cette story).
- [ ] **7. Propagation (grep du symptôme)** : `sans Docker`, `pas encore document`, `n'en décrit pas`, `compose pull`, `ubuntu-24`, `créditée.*soldée` sur tout le dépôt (code, fiches, doc-comments, tests, i18n des quatre locales, manuels, `website/`, README) ; traiter tous les sites **dans ce patch**.
- [ ] **8. Contrôles et gate** (§ suivant), Dev Agent Record, File List, Notes de version.

## Contrôles

- **PDF régénérés hors dépôt, jamais commités** : copier `docs/manual/` dans `kesh-gate-logs/e110-9/manuel/` (comme `scripts/manuel-identite.sh` : `shared/` et `screenshots/` compris), `make admin user` **là**, puis, de chaque PDF, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de greper (phrases coupées sur deux lignes). Sondes : § 4 (étape avant « Tirer la nouvelle image »), § 5 (c), § 3 (les titres et les commandes de la sous-section). **Sonde positive d'abord** : la même commande sur un PDF qui contient la phrase cherchée (le texte avant, pour l'ancienne phrase), sinon un grep vide est sans valeur. Aucun `undefined reference`, `Rerun to get` ni `multiply defined` au `.log`.
- **Scripts de test du manuel** : `cargo test -p kesh-api --test textes_coherents` (G19 : URL `raw.githubusercontent.com` au tag, garde G29 sur les `\input`, G7, G25, etc. : le README et les manuels touchés) ; `python3 -I scripts/manuel-decoupe.py assembler docs/manual/fr/admin-manual.tex > /dev/null` (le maître se réassemble) ; `bash scripts/manuel-identite.sh origin/main` est **attendu rouge** ici (le texte change) : ne pas le lancer pour prouver une identité, seulement pour relire son diff.
- **Langage clair** : phrases ≤ 25 mots, étapes ≤ 20, paragraphes ≤ 5 phrases, impératif, voix active, comptés sur le texte neuf (`docs/manual/guide-de-redaction.md`) ; pas de sigle sans explication ; commandes en `\keshcommand`, chemins en `\keshpath`.
- **Frontend** (le fichier de garde et les specs touchent `frontend/`) : `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`, sous `scripts/mem-guard.sh`.
- **Scripts de CI** : `bash scripts/tests/ci-seuls-artefacts.test.sh` (la garde de `ci.yml`, et la ligne neuve si retenue).

## Gate adapté aux fichiers touchés

- **Pas de Rust compilé** (aucun `crates/` touché hors `textes_coherents`, qui est un test existant) : `cargo fmt` et `clippy` ne s'appliquent pas aux fichiers modifiés ; **lancer** `cargo test -p kesh-api --test textes_coherents` (gate ciblé, verrou `flock` et `mem-guard`). Le gate complet de la clôture est celui de l'epic (§ *Gates* du fichier d'epic) ; **cette fiche n'affirme que ce qui a tourné** : écrire « gate ciblé `binary(textes_coherents)` vert, gate complet à la clôture d'epic ».
- **E2E : les sept specs modifiées, en local, au dernier commit de code** (`date-filtre-frappe`, `fx-entries`, `invoice-create-unknown-outcome`, `journal-entry-unknown-outcome`, `supplier-invoice-unknown-outcome`, `email-templates`, et `company-name-header` si le helper y est repris), montage de `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8`, `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64`, **sans pipe sur le runner**). « Vert » = seulement les échecs attendus ; un rouge se juge **fichier par fichier** contre `docs/testing.md` § *Les échecs attendus*, **rejoué sur `main`** avant d'être classé. La suite complète tourne au dernier commit de code de l'epic (gate de la 110-10), non ici : **dire laquelle a tourné**.
- **Workflows** : § 2 (essai sur branche, CodeQL lancé à la main). La CI de la PR vérifie `ci.yml` ; `release.yml` ne se vérifie qu'à un tag : d'où l'essai.
- **Recette visuelle** : aucun contrôle visible de l'application ne change ; **rien à capturer** (le manuel se relit en PDF hors dépôt).
- **Base de gate** : remise à zéro avant tout gate complet (§ *Base de gate*) ; `docker compose` depuis le dépôt principal seulement ; la base de l'installation jetable du § 3 est une `kesh_<clé>`.

## Notes de version (pour le CHANGELOG, assemblé à la release)

- **Manuel d'administration** : l'installation **depuis les sources** est décrite (Docker reste la voie la plus simple) ; la mise à jour dit de changer d'abord le numéro de version quand l'image est fixée.
- **Manuel utilisateur et guide de l'API** : les refus de l'annulation d'un rapprochement groupé disent « dont le reste a été soldé » au lieu de « soldée », qui se lisait « payée ».
- Pas d'effet pour l'utilisateur, aucune migration, **aucun changement de contrat** de l'API. Outillage interne (non à écrire au CHANGELOG) : contrôles E2E « aucun message » devenus stricts ; `release.yml` et `codeql.yml` sur Ubuntu 26.04 (**repli** si le job `docker` rougit à l'étape *Wait for MariaDB* : remettre `ubuntu-24.04` et rejouer le tag).

## Angles morts assumés (les cas rares s'écrivent)

- G3 ne voit pas un locator de toast construit par variable ou par rôle ARIA : cas rare, rien de codé.
- Le helper ne prouve rien d'un toast qui paraîtrait **plus de deux images après** l'événement précédent : l'attente est celle de l'événement, non un délai ; cinq secondes de `toHaveCount(0)` n'y changeraient rien non plus.
- La mise à jour **depuis les sources** n'est écrite que si elle a été rejouée ; le démarrage comme service système, la rotation des journaux et les autres distributions Linux que celle de l'épreuve ne sont pas décrits.
- `deploy-pages.yml` reste sur `ubuntu-latest` (garde de `ci.yml` : non concerné ; hors de l'issue).

## Questions pour Guy

**Q1. Étendue de #1907.** « Possible depuis les sources » dit la promesse du README ; le manuel prend un engagement plus fort s'il décrit une procédure. **Recommandation** : décrire **l'installation, le démarrage et la mise à jour** (cette dernière seulement si elle se rejoue), **sans** service système ni autre distribution, et écrire noir sur blanc que cette voie n'est **pas éprouvée par les recettes de Kesh** (seule l'image Docker l'est) : le support se fait sur l'image. La fiche suit cette recommandation sauf avis contraire.

**Q2. `release.yml` en v0.27.1, ou plus tard ?** Le changement ne s'éprouve qu'à un tag ; la fiche le fait éprouver **sans tag** par une branche d'essai, que l'orchestrateur pousse puis supprime. **Recommandation** : le faire dans cette release, avec l'essai ; si l'essai n'est pas possible, **sortir `release.yml`** (garder `codeql.yml`) et laisser #1966 ouverte pour lui, plutôt que d'attendre la release pour savoir. Un échec à ce workflow survient avant la publication de l'image : rien d'irréversible, mais la release attendrait le repli.

## Change Log

- 2026-12-19 — Fiche rédigée (Sonnet 5.5). Écarts avec les issues, lus au code : #1989 compte **neuf** sites (trois de plus que l'issue, numéros dérivés) et son constat est **périmé pour l'erreur** (toast durable depuis la 98-7) ; #1275 : numéros des sites dérivés, **quatre** sites vivants ; #1908 : moitié déjà faite (Installation), reste Mise à jour ; #1907 : un piège absent de l'issue, **mold** imposé par `.cargo/config.toml` à tout clone ; #1966 : l'image `ubuntu-26.04` est établie par les runs de `main` (six jobs verts), `release.yml` demande un `--skip-ssl` au `mysqladmin ping` (à éprouver). Validation à lancer (§ *Review Iteration Rule*).

## Dev Agent Record

### Agent Model Used

*(à remplir)*

### Debug Log References

*(à remplir : journaux dans `kesh-gate-logs/e110-9/`)*

### Completion Notes List

*(à remplir)*

### File List

*(à remplir)*
