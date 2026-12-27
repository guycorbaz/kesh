# Manuels Kesh

Documentation officielle Kesh au format LaTeX → PDF, organisée en trois manuels :

| Manuel | Fichier source FR | Public cible | Description |
|--------|-------------------|--------------|-------------|
| **Manuel administrateur** | `fr/admin-manual.tex` (maître) et `fr/chapitres/administration/` | Administrateurs système / DevOps PME | Installation, configuration, déploiement, sauvegarde, mise à jour, conformité OLICo |
| **Manuel utilisateur** | `fr/user-manual.tex` (maître) et `fr/chapitres/utilisateur/` | Utilisateurs finaux (PME, fiduciaires, comptables) | Toutes les fonctionnalités Kesh : auth, plan comptable, écritures, factures QR Bill, import bancaire, rapports, exports |
| **Brochure marketing** | `fr/marketing-brochure.tex` (traduite : `en/marketing-brochure.tex`) | Prospects, partenaires, presse | Présentation commerciale courte, différenciateurs, cas d'usage, call-to-action |
| **Fiche technique** | `fr/datasheet.tex` (traduite : `en/datasheet.tex`) | Intégrateurs, administrateurs, prospects techniques | Normes et formats, installation, sécurité, intégration, technologies, licence et limites, sur deux pages ; `make datasheet`, `make datasheet-en` |

**Rédaction** : tout texte neuf ou réécrit suit le [guide de rédaction](guide-de-redaction.md) (langage clair, ISO 24495-1, sections en trois parties, glossaire comptable).

## Structure du répertoire

```
docs/manual/
├── README.md                    # Ce fichier
├── Makefile                     # Build via xelatex
├── chapitres.txt                # Liste fermée des chapitres (source unique, voir plus bas)
├── shared/                      # Assets partagés
│   ├── kesh-style.sty           # Style LaTeX commun (couleurs, polices, boîtes)
│   └── kesh-logo.svg            # Logo Kesh (copie depuis website/img/logo.svg)
├── fr/                          # Sources canoniques (français)
│   ├── admin-manual.tex         # Maître : préambule, page de garde, une ligne \input par chapitre
│   ├── user-manual.tex          # Maître du manuel utilisateur
│   ├── chapitres/
│   │   ├── administration/      # Un fichier par chapitre du manuel d'administration
│   │   └── utilisateur/         # Un fichier par chapitre du manuel utilisateur
│   └── marketing-brochure.tex
├── de/                          # Traductions allemandes (à compléter — voir README.md)
├── it/                          # Traductions italiennes (à compléter)
└── en/                          # Brochure anglaise (marketing-brochure.tex) ; manuels à traduire
```

## Build

### Prérequis

- **xelatex** (TeX Live ≥ 2021 recommandé)
- **Polices** : TeX Gyre Heros (inclus TeX Live par défaut). Optionnel pour un rendu plus moderne : Inter + JetBrains Mono.

Sur Debian/Ubuntu :
```bash
sudo apt install texlive-xetex texlive-latex-extra texlive-fonts-extra fonts-inter fonts-jetbrains-mono
```

Sur macOS (Homebrew) :
```bash
brew install --cask mactex
brew install --cask font-inter font-jetbrains-mono
```

### Compilation

```bash
# Tous les PDF FR (canoniques)
make

# Manuel administrateur seul
make admin

# Manuel utilisateur seul
make user

# Brochure marketing seule
make brochure

# Brochure marketing anglaise
make brochure-en

# Fiche technique, française puis anglaise
make datasheet datasheet-en

# Les PDF versionnés : tous les français, la brochure et la fiche technique anglaises
make fr brochure-en datasheet-en

# Toutes les langues disponibles (FR + traductions présentes)
make all-langs

# Nettoyer les fichiers temporaires LaTeX
make clean

# Nettoyer tout (y compris les PDF)
make distclean
```

Les PDF sont générés dans le même répertoire que les sources `.tex`. Par exemple :
- `fr/admin-manual.tex` → `fr/admin-manual.pdf`

Chaque PDF dépend aussi des fichiers de ses chapitres : un chapitre modifié fait reconstruire son manuel.

## Un fichier par chapitre

Le manuel utilisateur et le manuel d'administration sont coupés en **un fichier `.tex` par chapitre** :
un chapitre est un `\section`, précédé de sa bannière `%%───`, et vit dans
`fr/chapitres/utilisateur/<nom>.tex` ou `fr/chapitres/administration/<nom>.tex`. Le **fichier maître**
(`fr/user-manual.tex`, `fr/admin-manual.tex`) garde le préambule, la page de garde, la table des
matières et la fin du document, et porte **une ligne `\input{chapitres/<manuel>/<nom>}` par chapitre** :
l'ordre de ces lignes est l'ordre des chapitres dans le PDF. Entre la première ligne `\input` et le
`\clearpage` qui ouvre la fin du document, le maître ne porte que des lignes `\input`, vides ou de
commentaire : ni texte, ni `\section`, ni `\subsection`. La brochure n'est pas coupée.

- **Lire un manuel.** Un test ou un script lit le **texte assemblé**, jamais le maître seul, qui ne porte
  plus de texte : `texte_manuel_assemble` (`crates/kesh-api/tests/common/manuel.rs`), `lire()` de
  `textes_coherents.rs`, ou `python3 -I scripts/manuel-decoupe.py assembler fr/user-manual.tex`.
- **Mesurer un chapitre.** `scripts/langage-clair.py` reçoit le fichier du chapitre ; il refuse un
  maître (code 2).
- **Fin de fichier.** Chaque chapitre finit par le saut de ligne de sa dernière ligne, tel qu'à la coupe.
  La plupart finissent par une ligne vide ; `utilisateur/facturation.tex` et
  `administration/installation.tex` non. Un éditeur qui retire ou ajoute une ligne finale change le
  texte assemblé (pas le PDF), et la preuve d'identité le signale (contrôle 1).

### Liste des chapitres

`chapitres.txt` (ce dossier) est la **liste fermée** des chapitres et sa **source unique** : une ligne
`<manuel>/<nom>` par chapitre, dans l'ordre des `\input` du maître ; lignes vides et lignes `#` ignorées.
La lisent `scripts/manuel-decoupe.py`, la garde G29 et `manuels_fr()`
(`crates/kesh-api/tests/textes_coherents.rs`), le test des taux de TVA de
`crates/kesh-db/src/repositories/vat_rates.rs` et le corpus de
`crates/kesh-api/tests/configuration_transmise.rs` ; aucun ne la recopie.

**Ajouter un chapitre.** La story qui ajoute un chapitre ajoute, dans le même commit, trois choses : le
fichier `fr/chapitres/<manuel>/<nom>.tex`, sa ligne `\input` au maître, et sa ligne `<manuel>/<nom>` à
`chapitres.txt`. Sinon G29 rougit : sur un fichier absent de la liste, une ligne sans fichier, une
ligne en double, une fin de ligne CRLF, ou un ordre de la liste différent de celui du maître ; son
message dit quoi ajouter ou retirer. Le nom ne suit pas le titre : un titre réécrit garde son fichier,
ce qui laisse Git suivre l'historique. Un chapitre ajouté ou retiré **pendant un report** se fait à la
main (voir plus bas).

### Outils

- `scripts/manuel-decoupe.py` : `couper` (la coupe initiale d'un maître monolithique), `assembler` (le
  texte du manuel entier sur la sortie standard, octet pour octet) et `recouper` (report d'une branche,
  ci-dessous). `couper` et `recouper` refusent (code 2) un marqueur de conflit et un nombre de
  `\section` différent du nombre de lignes de la liste pour ce manuel.
- `scripts/manuel-identite.sh <réf-git>` : la preuve que l'arbre de travail rend le même manuel qu'une
  référence — texte assemblé octet pour octet, PDF (`pdftotext -layout` brut et aplati, nombre de
  pages), `.toc`, `.out`, `\newlabel`, et `.log` final sans demande de reprise ni référence indéfinie.
  Code 0 identique, 1 écart, 2 emploi ou outil manquant. Il compile hors du dépôt et ne tourne pas en CI
  (la CI ne compile pas de LaTeX) ; la garde permanente est G29.

**Angles morts assumés** (cas rares, sans effet sur les comptes ni les données) : un `\input` imbriqué
dans un chapitre n'est pas suivi ; `couper` prend pour début de la fin du document le **dernier**
`\clearpage` seul sur sa ligne : un monolithe dont la fin n'en porte pas couperait au dernier
`\clearpage` du dernier chapitre, ce que la preuve d'identité ne voit pas (le texte est seulement
déplacé) — la relecture du diff du maître le voit ; un `.tex` égaré dans `fr/chapitres/` hors des
dossiers `utilisateur/` et `administration/`, ou dans un sous-dossier de l'un d'eux, n'est vu par
aucun contrôle (il n'entre dans aucun PDF).

### Reporter une branche

Une branche partie d'avant la coupe modifie `fr/user-manual.tex` ou `fr/admin-manual.tex` d'un seul
tenant ; à la reprise de `main`, le maître entre en conflit. Dans la branche qui reporte, pour chaque
manuel touché (`user-manual.tex` avec `utilisateur`, `admin-manual.tex` avec `administration`) :

0. `git merge origin/main` ; sur les maîtres en conflit, reprendre ceux de `main`, déjà courts (leurs
   chapitres sont déjà là) :
   `git checkout origin/main -- docs/manual/fr/user-manual.tex docs/manual/fr/admin-manual.tex`.
   Un dossier de travail propre au report, hors du dépôt : `T=$(mktemp -d)`.
1. Le monolithe de `main` :
   `python3 -I scripts/manuel-decoupe.py assembler docs/manual/fr/user-manual.tex > $T/main.tex`.
2. Les monolithes d'avant la coupe, par `git show` — celui du point de départ et celui de la branche :
   `git show $(git merge-base origin/main <branche>):docs/manual/fr/user-manual.tex > $T/base.tex` et
   `git show <branche>:docs/manual/fr/user-manual.tex > $T/branche.tex` ; puis la fusion à trois voies :
   `git merge-file -p $T/main.tex $T/base.tex $T/branche.tex > $T/fusion.tex`. Son code de sortie
   est le nombre de conflits : non nul, on résout `$T/fusion.tex` à la main avant de continuer.
3. `python3 -I scripts/manuel-decoupe.py recouper utilisateur $T/fusion.tex` récrit le maître et
   redistribue le texte dans les chapitres. Il refuse (code 2) un marqueur de conflit restant, et un
   nombre de `\section` différent du nombre de lignes de `chapitres.txt` pour ce manuel : **un chapitre
   ajouté ou retiré par la branche se reporte à la main** (maître, liste et fichier).
4. Contrôle : `python3 -I scripts/manuel-decoupe.py assembler docs/manual/fr/user-manual.tex | cmp - $T/fusion.tex`
   (le contrôle 1 de la preuve d'identité, contre la fusion : `manuel-identite.sh` ne s'applique pas,
   la référence ayant changé), puis `git add docs/manual/fr`. La garde G29
   (`cargo nextest run -p kesh-api --test textes_coherents -E 'test(g29)'`) ne se lance qu'une fois
   **tous** les conflits de la fusion résolus, ceux du code compris : avant, le crate ne compile pas.

Variante d'un contributeur à commit unique : `git rebase --onto origin/main <ancien commit> <branche>`
produit le même conflit sur le maître ; on suit les étapes 0 à 4 sur le commit rejoué.

## Style et look

Les manuels utilisent un **style moderne**, pas le défaut LaTeX (Computer Modern) :

- **Polices** : Inter (si installée) ou TeX Gyre Heros (fallback) — sans-serif moderne style Helvetica.
- **Couleurs brand** : palette cohérente avec le design system frontend Kesh (`#1e40af` primary blue, `#3b82f6` light, `#16a34a` success, etc.).
- **Mise en page** : marges aérées (2.5–2.8 cm), interligne 1.5, paragraphes espacés sans indentation.
- **Boîtes d'information** : `\keshnote{}`, `\keshtip{}`, `\keshwarning{}`, `\keshdanger{}` (style filets colorés à gauche, fond légèrement teinté).
- **Code source** : fond sombre `#0F172A`, texte clair, coloration syntaxique via `listings`.
- **Tableaux** : style `booktabs` (pas de bordures lourdes, en-têtes colorés).
- **Liens hypertexte** : couleur brand `keshPrimary`, sans cadre.

Le fichier `shared/kesh-style.sty` centralise toute la configuration. Modifier ce fichier propage le changement à tous les manuels.

## Mise à jour à chaque release

> ⚠️ **Important** : les manuels Kesh sont versionnés et doivent être mis à jour **à chaque release** du logiciel.

### Process de mise à jour à une release `vX.Y.Z`

1. **Mettre à jour les variables produit** dans `shared/kesh-style.sty` :

   ```latex
   \providecommand{\keshVersion}{X.Y.Z}
   \providecommand{\keshReleaseDate}{YYYY-MM-DD}
   \providecommand{\keshTargetRelease}{vX.Y}
   ```

2. **Mettre à jour le contenu des manuels** pour refléter les nouvelles fonctionnalités, changements UI, breaking changes, etc. :
   - **Manuel administrateur** : nouvelles env vars, nouvelles migrations DB, changements docker-compose, nouvelles dépendances.
   - **Manuel utilisateur** : nouvelles features, nouvelles routes UI, nouveaux workflows, captures écran à mettre à jour.
   - **Brochure marketing** : nouveau pitch si positionnement évolue, mise à jour de la roadmap visible, nouveaux différenciateurs.

3. **Rebuild les PDF** :

   ```bash
   make distclean && make fr brochure-en datasheet-en
   ```

4. **Versionner les PDF au tag de la release** :
   - Les PDF générés (`fr/*.pdf`, `en/marketing-brochure.pdf`, `en/datasheet.pdf`) sont commités dans le dépôt et se lisent au tag `vX.Y.Z`. Ils sont aussi joints à la release GitHub, **à la main**, nommés avec la version (`kesh-manuel-utilisateur-X.Y.Z.pdf`, `kesh-manuel-administrateur-X.Y.Z.pdf`, `kesh-brochure-X.Y.Z.pdf`, la brochure anglaise `kesh-brochure-en-X.Y.Z.pdf`, et les deux fiches techniques `kesh-fiche-technique-X.Y.Z.pdf` et `kesh-datasheet-en-X.Y.Z.pdf`) : `.github/workflows/release.yml` n'attache aucun fichier (#746).

5. **Vérifier la cohérence** entre :
   - Le contenu des manuels.
   - Le `README.md` du repo (fonctionnalités, installation).
   - Le `CHANGELOG.md` (si présent).
   - Le sprint-status.yaml (sources de vérité projet).

### Process de release automatisé (futur Epic 10)

L'objectif Epic 10 est d'automatiser cette mise à jour via un workflow GitHub Actions déclenché par les tags `v*.*.*` :

```yaml
# .github/workflows/release.yml (extrait conceptuel)
on:
  push:
    tags: ['v*.*.*']
jobs:
  build-manuals:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: sudo apt-get install texlive-xetex texlive-latex-extra fonts-inter fonts-jetbrains-mono
      - run: cd docs/manual && make all-langs
      - uses: softprops/action-gh-release@v2
        with:
          files: docs/manual/*/*.pdf
```

Cette automatisation est suivie dans l'issue GitHub Epic 10 (à créer pré-kickoff).

## Traductions DE/IT/EN

La brochure marketing est traduite en anglais (`en/marketing-brochure.tex`, `make brochure-en`) ; toute modification de la brochure française s'y reporte. Les manuels utilisateur et d'administration, et les traductions allemande et italienne, sont **à compléter** dans des stories séparées. La source canonique est le français (FR).

Pour ajouter une traduction d'un manuel :

1. Copier le maître et ses chapitres depuis `fr/` vers le dossier langue cible :
   ```bash
   cp fr/admin-manual.tex de/admin-manual.tex
   mkdir -p de/chapitres && cp -r fr/chapitres/administration de/chapitres/
   ```
2. Adapter le préambule du fichier copié pour charger le bon babel :
   ```latex
   \usepackage[ngerman]{babel}  % DE
   % \usepackage[italian]{babel}  % IT
   % \usepackage[english]{babel}  % EN
   ```
3. Traduire intégralement le contenu (titres, sections, paragraphes, listes, boîtes d'information, captions tableaux).
4. Conserver les références techniques inchangées (noms de variables, chemins de fichiers, commandes shell, snippets de code).
5. Lancer `make all-langs` pour vérifier la compilation.
6. Faire reviewer par un native speaker idéalement (référence : Story 9-1 L4 « Traductions DE/IT/EN review par native speakers v0.2 »).

## Licence

Les manuels Kesh sont distribués sous la même licence que le logiciel Kesh : **[EUPL 1.2](https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)**.

## Contribuer

Pour signaler une erreur ou suggérer une amélioration des manuels :

- **Erreur factuelle ou incohérence avec le produit** : ouvrir une issue GitHub avec le template `bug_report.yml`.
- **Amélioration éditoriale ou nouvelle section** : ouvrir une issue avec `feature_request.yml`.
- **Traduction d'un manuel** : ouvrir une PR avec le contenu traduit + référencer l'issue de tracking de la traduction.

Toute issue / PR doit référencer la version Kesh ciblée et indiquer si elle doit attendre la prochaine release ou être publiée en hotfix de documentation.
