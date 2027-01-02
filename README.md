# Kesh

[![CI](https://github.com/guycorbaz/kesh/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/guycorbaz/kesh/actions/workflows/ci.yml)
[![Release](https://github.com/guycorbaz/kesh/actions/workflows/release.yml/badge.svg)](https://github.com/guycorbaz/kesh/actions/workflows/release.yml)
[![Docker Pulls](https://img.shields.io/docker/pulls/gcorbaz/kesh)](https://hub.docker.com/r/gcorbaz/kesh)
[![Docker Image Version](https://img.shields.io/docker/v/gcorbaz/kesh?sort=semver&label=docker)](https://hub.docker.com/r/gcorbaz/kesh/tags)
[![Docker Image Size](https://img.shields.io/docker/image-size/gcorbaz/kesh?sort=semver)](https://hub.docker.com/r/gcorbaz/kesh/tags)
[![License: EUPL 1.2](https://img.shields.io/badge/license-EUPL--1.2-blue.svg)](https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
[![Rust](https://img.shields.io/badge/rust-1.97-orange.svg)](https://www.rust-lang.org/)
[![SvelteKit](https://img.shields.io/badge/svelte-5-ff3e00.svg)](https://svelte.dev/)

**Kesh est un logiciel de comptabilité suisse pour indépendants, associations et petites entreprises.**
Il tient vos livres en partie double, émet vos factures avec QR-facture et suit votre banque.

Kesh est libre et gratuit. Vous l'installez sur votre propre serveur : vos livres sont enregistrés chez vous.

> [!IMPORTANT]
> **Kesh est en développement actif : les versions se suivent vite, et certaines modifient la base de données.**
> Avant chaque mise à jour, lisez impérativement les [notes de version](https://github.com/guycorbaz/kesh/releases) de toutes les versions que vous franchissez, puis faites une sauvegarde complète.
>
> *Kesh is under active development. Before every update, you must read the [release notes](https://github.com/guycorbaz/kesh/releases) of every version you go through, then make a full backup.*

![Le tableau de bord de Kesh : revenus et dépenses par mois avec le total de l’exercice, principaux postes de charges](website/img/vitrine/accueil-graphiques.png)

*Le tableau de bord : les revenus et les dépenses de l'exercice, mois par mois, et les principaux postes de charges.*

## Table des matières

- [Ce que fait Kesh](#ce-que-fait-kesh)
- [En images](#en-images)
- [Installer Kesh](#installer-kesh)
- [Documentation](#documentation)
- [Pile technique](#pile-technique)
- [Développement](#développement)
- [Tests](#tests)
- [Structure du projet](#structure-du-projet)
- [Architecture](#architecture)
- [Contribuer](#contribuer)
- [Licence](#licence)

## Ce que fait Kesh

### Facturer

- Créez vos factures en PDF, avec la QR-facture selon la norme SIX 2.2.
- Envoyez une facture par e-mail, directement depuis Kesh.
- Suivez les échéances et envoyez des rappels.
- Enregistrez une facture qu'un autre outil a émise, avec son numéro, ses montants et son PDF d'origine.
- Annulez une facture validée par un avoir, qui passe son écriture.
- Donnez à chaque article des prix datés : la facture prend celui de sa date.
- Posez un code TVA sur chaque ligne de facture, d'avoir et d'article, et sur le numéro TVA du client ; Kesh propose le code et sait marquer l'autoliquidation d'un client de l'Union européenne.

### Gérer des loyers

- Inscrivez vos immeubles, ce que vous y louez et vos baux, avec l'historique de chaque loyer.
- Préparez les factures de loyer du mois, validez-les ensemble et imprimez-les en un seul PDF.
- Encaissez-les au rapprochement bancaire, y compris un loyer sans TVA payé jusqu'à un mois d'avance : Kesh dit quel mois est réglé et ce qui reste dû.
- Kesh ne facture pas encore les charges, et facture entiers les mois d'entrée et de sortie : vous corrigez le brouillon.

### Payer vos fournisseurs

- Enregistrez les factures reçues, avec leur compte de charge et le code de leur TVA, la part déductible et l'impôt sur les acquisitions.
- Déposez vos documents reçus, en PDF ou en image : Kesh lit leur QR-facture quand il y en a une.
- Payez vos fournisseurs par un fichier pain.001, que vous importez dans votre e-banking.

### Suivre la banque

- Importez vos relevés bancaires au format CAMT.053 ou CSV.
- Importez aussi les relevés CSV de Wise, de PayPal et de Stripe, frais compris. Ceux de PayPal et de Stripe se téléchargent aussi sans fichier, une fois l'accès réglé par l'administrateur.
- Kesh propose les rapprochements entre relevé et écritures : vous acceptez ou refusez chacun.
- Lettrez les comptes de tiers et consultez les postes ouverts à une date.

### Tenir les comptes

- Comptabilité en partie double, sur un plan comptable suisse : PME, indépendant ou association.
- TVA suisse : taux, codes TVA sur les factures, les avoirs et les factures reçues, et décompte AFC (méthode effective, contre-prestations convenues ou reçues ; méthode TDFN, contre-prestations convenues) tiré du grand livre, avec son fichier XML ; le décompte déposé se fige, se comptabilise (méthode effective) et se paie par le rapprochement bancaire.
- L'échéancier de la TVA montre les dates de remise et de paiement ; les acomptes du décompte annuel s'y suivent, et Kesh propose les corrections au passage des contre-prestations convenues aux reçues, ou l'inverse.
- Joignez à une écriture ses pièces justificatives : un reçu, un contrat, tout fichier jusqu'à 10 Mio.
- Comptes analytiques, pour suivre un immeuble, un véhicule ou une activité.
- Comptabilité en plusieurs devises, si vous l'activez.
- Gelez un compte jusqu'à une date : plus aucune écriture ne le touche.

### Voir clair

- Le tableau de bord montre vos revenus, vos dépenses et vos principaux postes de charges.
- Bilan, compte de résultat, balance, journaux et grand livre s'exportent en PDF ou en CSV.
- La balance âgée montre ce que vos clients doivent encore, par ancienneté.
- La clôture d'un exercice le verrouille ; les soldes du bilan passent seuls à l'exercice suivant.

### Garder la main

- Kesh s'installe sur votre serveur, avec Docker, et y enregistre vos livres.
- Une sauvegarde complète tient dans un fichier `.keshbackup` ; par défaut, Kesh en écrit une chaque jour.
- Une API, avec des clés en lecture seule ou en lecture et écriture, ouvre Kesh à vos outils.
- Un serveur MCP laisse un agent IA lire vos livres, sans rien y écrire.

Kesh accueille plusieurs utilisateurs, avec trois rôles : Administrateur, Comptable et Consultation.
Son interface existe en français, en allemand, en italien et en anglais ; chaque installation en emploie une.
Les traductions allemande, italienne et anglaise n'ont pas été relues par des locuteurs natifs, et certains refus du serveur restent en français.
Les manuels sont en français.

## En images

![Le bilan de Kesh : actifs, passifs et capitaux propres, groupés selon le plan comptable](website/img/vitrine/bilan.png)

*Rapports comptables, onglet Bilan : les actifs, les passifs et les capitaux propres, groupés selon le plan comptable.*

![Le plan comptable de Kesh : les comptes du plan PME](website/img/vitrine/plan-comptable.png)

*Plan comptable : les comptes du plan PME, avec leurs groupes.*

Les captures montrent une installation de démonstration, aux données inventées.

## Installer Kesh

La manière la plus simple d'installer Kesh est Docker : `docker compose`, avec l'image publiée `gcorbaz/kesh`.

1. Téléchargez le fichier `docker-compose.yml` et le modèle `.env.example`, au tag de la dernière version :

   ```bash
   mkdir kesh && cd kesh
   curl -fsSL https://raw.githubusercontent.com/guycorbaz/kesh/v0.34.0/docker-compose.yml -o docker-compose.yml
   curl -fsSL https://raw.githubusercontent.com/guycorbaz/kesh/v0.34.0/.env.example -o .env
   ```

2. Dans `.env`, remplissez le secret `KESH_JWT_SECRET`, puis décommentez et remplissez les deux mots de passe MariaDB.
   Générez chacun par `openssl rand -hex 32`.
   Décommentez aussi `KESH_ADMIN_PASSWORD` et remplacez sa valeur par un mot de passe généré par `openssl rand -base64 24`.
   Kesh crée alors l'administrateur avant d'ouvrir son port : personne ne peut le prendre à votre place.
   Notez ce mot de passe dans votre gestionnaire de mots de passe, puis réservez la lecture du fichier à son propriétaire : `chmod 600 .env`.
3. Dans `docker-compose.yml`, remplacez `latest` par le numéro de version de la release, sans le `v` du tag (`gcorbaz/kesh:X.Y.Z`).
   Vous choisissez ainsi le moment des mises à jour, et vous faites votre sauvegarde avant.
   Avant chaque mise à jour, lisez les [notes de version](https://github.com/guycorbaz/kesh/releases).
4. Démarrez Kesh :

   ```bash
   docker compose up -d
   ```

5. Ouvrez `http://localhost` dans votre navigateur et connectez-vous avec l'identifiant `admin` et le mot de passe de l'étape 2. Retirez ensuite `KESH_ADMIN_PASSWORD` de `.env`, puis relancez `docker compose up -d`.

Pour créer le compte à l'écran `/setup` plutôt que dans `.env`, liez d'abord le port à `127.0.0.1` : voir le chapitre « Installation » du manuel d'administration.

Depuis un autre ordinateur en HTTP simple, la connexion échoue tant que le cookie de session exige HTTPS : posez `KESH_COOKIE_SECURE=false` dans `.env` (section « Déploiement LAN HTTP-only » du manuel d'administration), ou placez Kesh derrière un reverse proxy HTTPS.

Le [manuel d'administration](docs/manual/fr/admin-manual.pdf) donne le détail : HTTPS derrière un reverse proxy, NAS, sauvegardes, mises à jour.

L'installation directe est possible depuis les sources, mais elle n'est pas encore documentée.

## Documentation

- **Manuel utilisateur** : [`docs/manual/fr/user-manual.pdf`](docs/manual/fr/user-manual.pdf) — l'usage au quotidien, écran par écran.
- **Manuel d'administration** : [`docs/manual/fr/admin-manual.pdf`](docs/manual/fr/admin-manual.pdf) — installation, configuration, sécurité, sauvegardes, mises à jour.
- **Guide de l'API** : [`docs/api-external.md`](docs/api-external.md) — clés d'accès, points d'accès, exemples.
- **Guide du développeur** : [`docs/guide-developpeur.md`](docs/guide-developpeur.md) — le poste de dev, les contrôles locaux, les règles de travail.

## Pile technique

- **Backend** : Rust 1.97 (édition 2024), Axum, SQLx
- **Frontend** : SvelteKit 2 et Svelte 5, TypeScript, Tailwind CSS 4
- **Base de données** : MariaDB 10.11 ou plus récente (10.7 au minimum, pour le tri naturel de `NATURAL_SORT_KEY`)
- **Déploiement** : Docker Compose, application web seulement
- **Tests** : `cargo test` et `cargo nextest`, Vitest, Playwright

## Développement

### Prérequis

- Rust, à la version fixée par `rust-toolchain.toml` (installée d'office par rustup)
- Node.js 22.13 ou plus récent
- `mold` (éditeur de liens, avec gcc 12.1 ou plus récent) : `.cargo/config.toml` l'impose à l'édition de liens. Avec `RUSTFLAGS=''`, `cargo build -v` n'affiche plus `-fuse-ld=mold` dans la ligne de commande du lien ; un lien sans `mold` n'a pas été éprouvé. `scripts/gate-ci.sh` exige `mold` : il retire `RUSTFLAGS` (`env -i`).
- Docker et Docker Compose
- Pour les tests E2E : la locale `fr_CH.UTF-8` installée (`sudo locale-gen fr_CH.UTF-8`) — voir `docs/testing.md` § *Prérequis Playwright local*

### Lancer Kesh depuis les sources

```bash
git clone https://github.com/guycorbaz/kesh.git && cd kesh
bash scripts/install-hooks.sh        # refuse les commits directs sur main

# MariaDB de dev (en RAM), depuis le clone principal, jamais depuis un worktree
docker compose -f docker-compose.dev.yml up -d mariadb

# Backend, en natif sur le port 3000
DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh' \
KESH_JWT_SECRET="$(openssl rand -hex 32)" KESH_PORT=3000 \
KESH_ADMIN_BACKUP_DIR=/tmp/kesh-backup \
  cargo run -p kesh-api

# Frontend (rechargement à chaud), dans un autre terminal
cd frontend && npm install
KESH_BACKEND_URL=http://localhost:3000 npm run dev
```

L'application répond sur http://localhost:5173. Au premier accès, l'écran `/setup` crée l'administrateur.
`KESH_ADMIN_BACKUP_DIR` doit désigner un dossier inscriptible : sans lui, les imports et exports d'installation sont refusés.
`docker compose -f docker-compose.dev.yml up -d` lance aussi le backend dans un conteneur, sur le port 80.

### Commandes utiles

```bash
# Backend
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all

# Frontend
cd frontend
npm run check          # svelte-check
npm run build          # build de production
```

### Workflow Git

- Branche principale : `main`.
- Les commits sur `main` et les pull requests déclenchent la CI (tests et build).
- Les tags `v*.*.*` déclenchent la publication de l'image sur Docker Hub.

Les règles de travail (branches, revues, releases) sont dans [`docs/guide-developpeur.md`](docs/guide-developpeur.md).

## Tests

```bash
# Tests unitaires et d'intégration du backend
DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci' \
  cargo test --workspace -- --test-threads=1

# Tests unitaires du frontend
cd frontend && npm run test:unit

# Tests E2E Playwright
cd frontend && npm run test:e2e
```

Les tests d'intégration SQLx créent des bases éphémères `_sqlx_test_*`.
L'utilisateur `kesh` du conteneur de dev en a les droits, sans aucun droit global, comme en production.
Ces droits sont posés par `scripts/mariadb-init/01-dev-grants.sql` ; `scripts/test-fast.sh` les vérifie avant de compiler.
La recette complète est dans `docs/testing.md`.

## Structure du projet

```
kesh/
├── crates/                  # Backend Rust (workspace)
│   ├── kesh-core/           # Logique métier pure, sans I/O
│   ├── kesh-db/             # Persistance MariaDB, migrations
│   ├── kesh-api/            # Serveur HTTP Axum
│   ├── kesh-qrbill/         # QR-facture SIX 2.2 et PDF
│   ├── kesh-import/         # Parseurs CAMT.053 et CSV
│   ├── kesh-payment/        # Fichiers de paiement pain.001
│   ├── kesh-reconciliation/ # Rapprochement bancaire
│   ├── kesh-report/         # Bilan, compte de résultat, balance
│   ├── kesh-i18n/           # Traductions (Fluent) et formats suisses
│   └── kesh-seed/           # Données de démonstration
├── frontend/                # SvelteKit
├── docs/                    # Documentation, dont les manuels
├── scripts/                 # Outillage de développement et de release
├── website/                 # Site web de Kesh (GitHub Pages)
└── .github/workflows/       # CI et publication
```

## Architecture

### Une société par installation

Une installation de Kesh tient les livres d'une société. Le modèle la repère par `company_id` :

- **Jetons** : chaque jeton de session porte `user_id`, `role` et `company_id`.
- **Filtrage** : chaque requête filtre par le `company_id` du jeton (défense en profondeur).
- **Création** : l'assistant de configuration crée la société au premier démarrage.
- **Clé étrangère** : `users.company_id` NOT NULL, FK vers `companies.id`

Chaque utilisateur appartient à la société de l'installation. Le `company_id` entre dans le jeton à la connexion, et filtre l'accès aux comptes, contacts, factures et écritures.

### Recherche plein texte

Les recherches sur les colonnes de texte longues passent par un index `FULLTEXT` MariaDB (`MATCH AGAINST IN BOOLEAN MODE`) :

- **Colonnes indexées** : `contacts.name`, `products.name`, `products.description`, `journal_entries.description`.
- **`LIKE` conservé** sur les colonnes courtes et structurées (`email`, `invoice_number`, `payment_terms`).
- **Recherche par préfixe** : le repository ajoute `*` à la saisie (`Mar*` trouve `Marie`).
- **Limite** : un fragment pris au milieu d'un mot ne trouve rien (`argo` ne trouve pas `Camargo`).

Le détail est dans [docs/search-patterns.md](docs/search-patterns.md).

## Contribuer

Les contributions sont les bienvenues. Ouvrez d'abord une issue pour discuter d'un changement important, et lisez [`docs/guide-developpeur.md`](docs/guide-developpeur.md).

- Respectez les règles de qualité du code (`CLAUDE.md`).
- Ajoutez des tests pour toute nouvelle logique métier.
- `cargo fmt` et `cargo clippy` passent sans avertissement.

## Licence

Distribué sous licence [EUPL 1.2](https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12).
