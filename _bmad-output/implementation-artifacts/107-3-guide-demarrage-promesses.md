# Story 107-3 : le guide de démarrage ne promet que ce que Kesh fait (#1909)

Status: drafted

<!-- Fiche rédigée le 2026-12-16 (Opus 5.5) avec `bmad-create-story`, depuis `epic/107-nettoyage-0270` (partie de `origin/main` à `9d8340f3d`). Epic : `planning-artifacts/epic-107-nettoyage-0270.md`. Clé `sprint-status.yaml` : `107-3-guide-demarrage-promesses`. Toutes les lignes citées sont lues dans ce worktree. Aucun code écrit. Validation adversariale à suivre, par un autre agent. **Ajoutée à l'epic par l'orchestrateur**, au titre de « une promesse fausse dans la documentation est un défaut à corriger vite, sans issue » (décision de Guy du 2026-12-05) : Guy la confirme ou la retire. -->

## Story

En tant que lecteur du guide de démarrage rapide, je veux qu'il n'affirme que des choses que Kesh fait et que le manuel prouve, pour ne pas croire à une conformité (CO, normes) qu'aucun document de Kesh n'établit.

- Issue : [#1909](https://github.com/guycorbaz/kesh/issues/1909) (`documentation`, **P3**). Décision du Project Lead du 2026-12-04 : « aucune promesse sans preuve (c'est dangereux) ». **Texte seul** : aucun code, aucune migration, aucun changement de l'API.
- Modules de production touchés : **aucun**.

## Question ouverte pour le Project Lead

- **Retirer les phrases, ou retirer le guide ?** L'issue donne les deux voies (« retirer ou prouver chaque affirmation, ou retirer le guide au profit du manuel »). *Recommandation* : **retirer ou reformuler les phrases sans preuve et garder le guide** : il n'est plus lié du `README.md` (Story 77-33) mais trois gardes de `crates/kesh-api/tests/textes_coherents.rs` le lisent (`:266`, `:535`, `:1634`) et son contenu pratique (§ 3 à § 9) est exact. Retirer le fichier entier est une décision plus large (un document de moins, trois gardes à retoucher) : à ne prendre qu'à la demande de Guy.

## Le constat, relu au code de `main`

`docs/user-guide/fr/getting-started.md` (96 lignes). Phrase par phrase, ce qui est une promesse, sa preuve, et la décision proposée :

| Ligne | Phrase | Preuve | Décision |
|---|---|---|---|
| `:7` | « logiciel de comptabilité en partie double pour la Suisse, **conforme** : » | aucune : « conforme » promet un jugement qu'aucun document de Kesh n'établit | **retirer « conforme »** ; reformuler en « qui **gère** : » (ce qu'il fait) |
| `:9` | « **QR Bill 2.2** — génération de factures avec QR code SIX » | fiche technique `datasheet.tex:48` : « Spécification SIX 2.2. Kesh génère la facture en PDF… » ; manuel `facturation.tex:519` | **garder**, reformulé sans « conforme » (« QR-facture, spécification SIX 2.2 ») |
| `:10` | « **pain.001.001.09** — fichiers de paiement ISO 20022 (Swiss Payment Standards / SIX) » | `datasheet.tex:50` ; `factures-fournisseurs-et-paiements.tex:664` | **garder** |
| `:11` | « **CAMT.053.001.04** + CSV multi-encodage — import des relevés bancaires » | `import-bancaire.tex`, `comptes-bancaires.tex:67` (CAMT.053) ; **le « `.04` » et le « multi-encodage » sont à relire au code** (`crates/kesh-import`) | **garder après relecture du parseur** (tâche 1) ; sinon retirer le numéro de version |
| `:12` | « **CO Art. 957–958f** — journal d'audit comptable, **conservé 10 ans** » | **aucune** : le manuel dit « Kesh ne purge pas cet historique » (`conformite-legale-suisse.tex:87`) et le journal « se consulte à l'écran » (`annexes.tex:37`, CO art. 957a) ; **« conservé 10 ans » n'est écrit nulle part** : Kesh ne conserve rien dix ans (il ne purge rien : la durée relève de l'utilisateur) ; la fiche technique `datasheet.tex:58` dit seulement « conservation de dix ans comprise » pour dimensionner le disque | **retirer la ligne** ; renvoyer au chapitre « Conformité légale suisse » du manuel d'administration, qui dit ce que Kesh fait (journal d'audit, pas de purge) |
| `:14` | « Les données **ne quittent jamais la machine** » | **fausse** : Kesh envoie des courriels à votre demande (`bienvenue-dans-kesh.tex:32`), lit les cours de change (`exchange_rates_fetch`) et les relevés d'un prestataire de paiement (`configuration.tex:634`) ; l'export global les emporte hors de la machine par définition | **retirer la phrase** |
| `:14` | « hébergée localement (sur le NAS Synology de l'utilisateur, par exemple) » | l'installation sur un NAS est celle du manuel (`installation.tex`) | garder |
| `:18` | « Au premier démarrage de Kesh (**v0.1.2+**) » | numéro de version périmé ; règle du `CLAUDE.md` : « le corps des manuels décrit la dernière version, sans mention "depuis la version X" » | **retirer « (v0.1.2+) »** |
| `:20` | « procédure de **recovery break-glass** via `KESH_ADMIN_PASSWORD` » | `annexes.tex:17` (admin) ; `installation.tex:170` | garder (jargon : « procédure de secours », au choix du rédacteur) |
| `:42` | « réconciliation automatique (**FR47**) » | `FR47` est un numéro de la spec interne, sans sens pour l'utilisateur | **retirer « (FR47) »** |
| `:55`, `:66` | « la hiérarchie parent/enfants n'est pas remontée **v0.1** » ; « **Note v0.1** — … planifiée pour **Epic 12+** » | numéros de version et d'epic périmés ; « Epic N » est interdit dans un document pour l'utilisateur (CLAUDE.md, § *Documentation à synchroniser*) | **retirer** la note et la mention de version ; vérifier au code si le solde de la page d'accueil agrège encore le parent (sinon la consigne « NE PAS lier au compte parent » est à relire) |
| `:88` | « Génération PDF avec **QR Bill 2.2 conforme SIX** » | idem `:9` | **retirer « conforme SIX »** |
| `:78-82` | « **Automatique** avec score de similarité. **Manuelle**… **Éclatement**… » | `reconciliation-bancaire.tex` | garder (à relire contre le chapitre : tâche 1) |

*Cette table est un point de départ, non un inventaire clos* : la tâche 1 relit **chaque phrase** du guide contre le manuel et le code ; toute phrase qui affirme un fait sans preuve se retire ou se prouve. Ce que la fiche **ne fait pas** : refaire le guide, ni le réécrire en langage clair (Epic 77).

## Critères d'acceptation

1. **AC1** — Le guide ne contient plus « conforme », « conformité », « CO Art. 957 » ni « conservé 10 ans » : `grep -niE 'conform|957|958|10 ans|dix ans' docs/user-guide/fr/getting-started.md` : **aucune occurrence**.
2. **AC2** — « Les données ne quittent jamais la machine » (ou toute variante : `grep -niE 'jamais|quittent'`) est retirée.
3. **AC3** — Plus aucun numéro de version ni d'epic périmé : `grep -nE 'v0\.[0-9]|Epic [0-9]|FR[0-9]+' docs/user-guide/fr/getting-started.md` : aucune occurrence.
4. **AC4** — Chaque affirmation restante renvoie à une **preuve** que le Dev Agent Record cite (chapitre du manuel, ligne de la fiche technique, ou ligne de code), phrase par phrase ; la table de *Le constat* est complétée, ligne par ligne, de la décision prise.
5. **AC5** — Le guide renvoie, pour les normes et la conformité, à la **fiche technique** (`kesh-fiche-technique-X.Y.Z.pdf`) et au chapitre « Conformité légale suisse » du manuel d'administration, **sans** recopier leur contenu (consigne de Guy du 2026-12-15 : pas de répétition).
6. **AC6** — Les gardes restent vertes : `cargo nextest run -E 'binary(textes_coherents)'` (le guide est lu aux `:266`, `:535`, `:1634` ; la phrase `il détermine le plan comptable que Kesh met en place`, `:286`, **doit subsister**, ainsi que les numéros de comptes que la garde `:535` contrôle). Toute garde qui cite une phrase retirée se retouche **dans le même commit**.
7. **AC7** — Aucune ligne de code de production ne bouge ; `git diff --stat origin/epic/107-nettoyage-0270...HEAD` ne nomme que `docs/user-guide/fr/getting-started.md` et, au besoin, `crates/kesh-api/tests/textes_coherents.rs`.

## Tâches (le contrôle d'abord)

1. **Étape 0** : brancher depuis `epic/107-nettoyage-0270` (`story/107-3-guide-demarrage-promesses`) ; lire le guide entier ; **rejouer les `grep` de l'AC1 à l'AC3 sur `main`** : ils rendent des occurrences (le rouge de départ, journalisé) ; relire contre le manuel les phrases que la table marque « à relire » : `crates/kesh-import` (version CAMT et encodages), `reconciliation-bancaire.tex` (trois modes), le comportement du solde de la page d'accueil avec un compte parent (§ 3 bis).
2. **Garde d'abord** : `cargo nextest run -E 'binary(textes_coherents)'` sur `main` (vert), pour fixer l'état de départ des gardes qui lisent le guide.
3. **Réécrire** les phrases retenues par la table et par la relecture (AC1 à AC5).
4. **Rejouer** les `grep` (vides) et la garde (verte) ; si une garde cite une phrase retirée, la retoucher.
5. **Manuel** : aucune règle visible ; mais **le manuel** (`docs/manual/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) est relu pour trouver la **même promesse** (« conforme », « conservé 10 ans », « ne quittent jamais ») : un grep de la valeur sur `docs/manual/fr`, `README.md`, `website/` (FR et EN), `docs/manual/fr/datasheet.tex` et `marketing-brochure.tex` ; **toute occurrence trouvée est une promesse fausse du même ordre** : la corriger dans cette story si elle tient en une phrase d'un seul fichier, sinon la nommer au Dev Agent Record et proposer une story de correction (sans ouvrir d'issue, règle du 2026-12-05).
6. **Gates** : la modification est du Markdown, mais `textes_coherents.rs` est un test Rust : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(textes_coherents)'` ; gate complet seulement si `textes_coherents.rs` est retouché.

## Mutations

- **M1** : remettre « conforme » à la ligne 7 → l'AC1 (le `grep`) n'est plus vide ; **si une garde ne le voit pas**, c'est que l'AC1 vit dans la fiche et dans le contrôle de la tâche 4, non dans un test (voir *Angles morts*).
- **M2** : retirer la phrase « il détermine le plan comptable que Kesh met en place » → `textes_coherents` rouge (`:286`).

## Manuel

Aucune règle visible neuve. Le guide **renvoie** au manuel (AC5), sans le répéter.

## Angles morts assumés

- **Pas de garde nouvelle** contre le retour du mot « conforme » : une garde de mot interdit dans toute la documentation dépasse cette story (le manuel emploie légitimement « conformité » : chapitre « Conformité légale suisse »). *Variante simple* : le contrôle par `grep` de l'AC1 à l'AC3 est écrit au Dev Agent Record et se rejoue à chaque release avec l'audit de documentation (CLAUDE.md, § *Documentation à synchroniser*). Si Guy veut une garde, elle est une story à part.
- **Le guide n'est plus lié du README** : il reste un fichier du dépôt ; sa pertinence future est une décision de Guy (question ci-dessus).
- **Traductions** : le guide n'existe qu'en français.

## Notes de version

*Corrigé* — Le guide de démarrage rapide n'affirme plus de conformité que Kesh n'établit pas (CO, normes), ni que les données ne quittent jamais la machine ; renvoi à la fiche technique et au chapitre de conformité du manuel d'administration. (refs #1909)

## Dev Notes

- **Axes de la revue (à nommer dans chaque prompt de passe)** : phrase par phrase, chaque affirmation restante contre sa preuve ; **la propagation de la valeur** (`conform`, `957`, `10 ans`, `ne quittent`, `FR47`, `v0.1`, `Epic`) sur tout le dépôt documentaire (guide, README, `website/` FR et EN, manuels, brochure, fiche technique) ; le manuel **PDF compris** ; les gardes ; axes exercés et non exercés déclarés.
- Aucune donnée réelle, aucun nom de logiciel tiers dans la correction.

## Change Log

- 2026-12-16 — Fiche rédigée (Opus 5.5), ajoutée à l'Epic 107 par l'orchestrateur ; la promesse « les données ne quittent jamais la machine » est fausse (courriels, cours de change, relevés d'un prestataire) et s'ajoute à celles du texte de l'issue ; « conservé 10 ans » n'est écrit nulle part au manuel.
