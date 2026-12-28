# Story 120-10 : le nom des pièces du dépôt d'un décompte de TVA (#2287, et la part TVA de #2284, P1)

Status: in-progress

*Fiche rédigée le 2026-12-28 (Opus 5.6), code lu à `f173cc39c` (branche `epic/120-bugs`, 120-7a comprise). Suite de la 120-7a, § Hors périmètre. Release visée : v0.32.0 (provisoire). Ni migration, ni route, ni champ, ni code d'erreur neuf ; ni calcul, ni écriture, ni statut, ni verrou, ni règle de TVA changés.*

## Story

En tant qu'utilisateur qui joint des pièces à un décompte de TVA déposé,
je veux que leur nom se lise tel qu'il est et garde son extension,
afin de ne pas ouvrir un fichier pour un autre.

## Prémisses, lues au code

`A` = `crates/kesh-api/src` ; `V` = `frontend/src/lib/features/vat-returns`.

- **#2287** : `nom_d_origine` (`A/routes/vat_return_documents.rs:198`) coupe un nom à 255 octets par la fin : l'extension part avec.
- **#2284** : la même fonction ne retire que les caractères de contrôle. `quittance` + U+202E + `lmx.pdf` s'enregistre tel quel et se lit « quittancefdp.xml ».
- **À l'écran** : `V/VatReturnDocumentsPanel.svelte` montre le nom sans `isolateName` à quatre endroits : la liste, le nom accessible de *Télécharger*, le fichier choisi, le nom accessible de la zone de dépôt. Ses messages et notifications ne citent aucun nom.
- **Au téléchargement** : `content_disposition` et `triggerDownload` nettoient déjà le nom (120-7a).

## Correctif

1. Serveur : `nom_d_origine` disparaît, `document_storage::nom_de_la_piece` la remplace. Les attendus de son test restent.
2. Écran : `isolateName` aux quatre endroits. `vat-return-documents.api.ts` : le nom de repli se lit dans l'appel de `triggerDownload`, sans autre effet.
3. Gardes : les exemptions « TVA » se retirent, `noms_de_fichiers_garde.rs` (une) et `noms-de-fichiers-inventory.test.ts` (deux).
4. Guide de l'API et manuel : la phrase de la 120-7a nomme aussi ces pièces.

## Autres lectures du nom

| Lecture | Sort |
|---|---|
| Trace `vat_return.document_added` | écrite depuis la ligne enregistrée : propre pour une pièce neuve |
| `A/services/depots_tva.rs` (`PieceDuDepot`), `A/services/paiement_tva.rs` (`PieceLue`) | JSON de l'API, nom enregistré tel quel : angle mort pour un ancien nom ; l'écran ne montre pas celui de `PieceLue` |
| `kesh-report/src/documents.rs`, `entry-documents.ts` | justificatifs d'une écriture : la visionneuse et la liste des pièces isolent déjà le libellé (120-7a) |
| `A/exports/csv_tables.rs` | export CSV : angle mort de la 120-7a, inchangé |
| Écran *Journal d'audit* (`audit-log/+page.svelte`) | détail et auteur : contrôles de direction retirés à l'affichage ; la trace et son export CSV restent tels quels |
| `A/errors.rs` | aucun refus d'une pièce de TVA ne cite son nom |

## Critères d'acceptation

1. Une pièce jointe à un décompte s'enregistre, se rend et se trace sans caractère de contrôle, invisible ou de sens d'écriture ; `/` et `\` deviennent `_`.
2. Un nom de plus de 255 octets se raccourcit avant son extension (16 octets au plus).
3. Un ancien nom à U+202E s'affiche dans l'ordre de ses caractères aux quatre endroits de l'écran.
4. Les deux gardes couvrent ces fichiers sans exemption.
5. Le guide de l'API et le manuel nomment ces pièces.
6. Le journal d'audit montre un ancien nom dans l'ordre de ses caractères, sans changer la trace.

## Tâches

- [x] 1. Tests rouges : serveur, écran, gardes.
- [x] 2. Serveur.
- [x] 3. Écran.
- [x] 4. Guide de l'API et manuel.
- [x] 5. Mutations et contrôles ciblés.
- [x] 5 bis. Revue P1 : quatre LOW corrigés.
- [ ] 6. Capture, à la séance commune : panneau *Pièces du dépôt* d'un décompte déposé, dont une pièce porte **en base** le nom `quittance` + U+202E + `lmx.pdf` (à poser en SQL sur la base de démonstration, le serveur ne l'enregistrant plus). Avant : « quittancefdp.xml » ; après : « quittancelmx.pdf ». Seconde vue : un fichier du même nom choisi dans la zone de dépôt, avant l'envoi.
- [ ] 7. Gate complet et E2E complet, communs à l'epic.

## Notes de version (à reprendre au CHANGELOG)

- Pièces du dépôt d'un décompte de TVA : comme pour les autres fichiers reçus, les caractères invisibles et ceux qui changent le sens de lecture sont retirés du nom, et un nom trop long garde son extension.
- Journal d'audit : l'écran retire du détail et de l'auteur les caractères qui changent le sens de lecture ; l'export les garde.

## Angles morts assumés

- Les noms déjà enregistrés restent en base : un nom déjà coupé ne retrouve pas son extension ; l'API JSON, les exports CSV et la trace d'audit rendent un ancien nom tel quel.
- Au journal d'audit, seuls les contrôles de direction sont retirés : un caractère de largeur nulle reste dans le détail, sans rien changer à l'ordre de lecture.
- Rejoindre une pièce déjà jointe rend l'ancienne, avec son ancien nom.
- Les autres angles morts du nettoyage sont ceux de la 120-7a.

## Questions au Project Lead

Aucune.

## Dev Agent Record

**État au 2026-12-28 : développée, contrôles ciblés verts ; revue de code, capture, gate complet et E2E complet à venir.**

**Rouge, au commit des tests** : `nom_d_origine_borne_et_propre` (extension perdue), `le_nom_d_une_piece_dit_sa_vraie_extension` (U+202E et U+200B enregistrés), `chaque_fichier_non_exempte_nettoie_le_nom` ; à l'écran, le nom trompeur du panneau et l'inventaire des noms de fichiers.

**Vert, à la tête du code** :
- `kesh-api` : 137 tests (`vat_return_documents` et `document_storage` en unitaire ; binaires `vat_return_documents_e2e`, `noms_de_fichiers_garde`, `textes_coherents`), `fmt`, `clippy -p kesh-api --all-targets` ;
- frontend : Vitest de `src/lib/shared`, `features/vat-returns` et `features/reports`, 2064 tests ; `check` sans erreur ; `lint-i18n-ownership`.

**Mutations, toutes rouges, source restaurée** : `isolateName` retiré de chacun des quatre endroits (garde et test du panneau) ; `is_hidden_in_line` ramené aux seuls contrôles (#2284) ; coupe sans égard à l'extension (#2287) ; route qui enregistre le nom brut (le test HTTP seul rougit : la garde lit l'emploi de la fonction, non son argument).

**Non lancés** : Vitest entier, `build`, clippy du workspace, E2E Playwright, compilation du manuel.

**Après la revue P1** : au journal d'audit, le détail passe par `retirerLaDirection` et l'auteur par `isolateName` ; test vu rouge, puis vert. Les autres textes de la page viennent de Kesh (libellés, dates, messages d'erreur). Deux mutations, une par appel, rouges. Contrôles : Vitest de la page et de `src/lib/shared`, `check`, `lint-i18n-ownership`, binaire `textes_coherents` ; aucun Rust modifié.

## Change Log

- 2026-12-28 : fiche rédigée ; #2287 et la part TVA de #2284 sortent de la 120-7a.
- 2026-12-28 : développée (Opus 5.6), rouge puis vert, sept mutations ; contrôles ciblés seulement.
- 2026-12-28 : revue de code P1 (Sonnet, complète), 0/0/0/4, remédiée en un lot. L4 : journal d'audit à l'affichage. L1 à L3 : manuel et guide (nom au téléchargement, repli `piece.xml`, extension gardée). Passe ciblée à suivre. Tendance : 0/0/0/4.
- 2026-12-28 : passe 2 ciblée (Opus 5.6), 0/0/0/2, deux LOW de texte corrigés sans passe de plus (une phrase du manuel, place d'un test). Revue terminée. Tendance au-dessus de LOW : 0, 0. À la fermeture de #2284, dire qu'un ancien nom garde à l'écran ses caractères de largeur nulle, sans effet sur l'ordre de lecture.
