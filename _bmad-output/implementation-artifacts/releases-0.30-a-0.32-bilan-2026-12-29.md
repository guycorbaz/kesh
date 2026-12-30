# Bilan des releases v0.30.0, v0.31.0 et v0.32.0 — 2026-12-29

Trois releases sont parties en trois jours, les 27, 28 et 29 décembre. Ce bilan court les couvre ensemble. Les nombres sont recomptés depuis leur source : tags git, `sprint-status.yaml` lu à chaque tag, issues GitHub, exécutions de la CI, comptes rendus de gate.

## Ce qui est parti

| | v0.30.0 | v0.31.0 | v0.32.0 |
|---|---|---|---|
| Tag | 2026-12-27, `a3cffc2d7` | 2026-12-28, `2e3df367f` | 2026-12-29, `bea152e45` |
| PR de release | #2305 | #2310 | #2357 |
| Migrations | aucune | aucune | six, non breaking (112 → 118) |
| Stories passées à `done` | 18 | 13 | 70 |
| Fichiers modifiés | 234 | 298 | 1 132 |
| Issues au milestone, toutes fermées | 57 | 78 | 92 |

- **v0.30.0** : fin de l'Epic 113 (113-3, 113-6a, 113-6b), Epic 114, sept chapitres de manuel, #1666, et le P1 #2302 (une vente PayPal ou Wise pouvait être comptée deux fois), trouvé et corrigé le jour même.
- **v0.31.0** : Epic 119 (bugs simples), Epic 118 sauf un lot, bouton « Réactiver » d'un contact archivé.
- **v0.32.0** : Epics 41, 86, 87 et 115 d'un contributeur (justificatifs sur les écritures, TVA, factures externes ; PR #2269, #2289, #2308 et #2311), Epic 120, cinq chapitres de manuel, #2297 et #2309.
- **Images et PDF** : `release.yml` est vert trois fois ; six PDF sont joints à chaque release. `kesh_version_min_required` reste à 0.17.6.
- **NAS** : en 0.31.0 au moment du bilan. La v0.32.0 porte six migrations : la sauvegarde complète vient d'abord, et le retour en arrière ne se fait que par elle.

**L'Epic 118 reste ouvert** : il lui manque le lot B de la 118-6 (#2006 et le solde). **Les Epics 113 et 114 sont encore `in-progress` au registre**, alors que toutes leurs stories sont closes et publiées en v0.30.0.

## Décompte au tag

| Tag | Issues ouvertes | Bugs | P1 |
|---|---|---|---|
| v0.29.0 | 843 (798 relevées ce jour-là) | 278 (263) | 5 |
| v0.30.0 | 797 | 264 | 3 |
| v0.31.0 | 728 | 201 | 3 |
| v0.32.0 | **650** | **177** | **3** |

- **Méthode** : les tags v0.29.0 à v0.31.0 sont reconstitués depuis les dates d'ouverture et de fermeture, avec les étiquettes d'aujourd'hui ; la v0.32.0 est relevée à 13 h 07, une fois fermées les issues de sa PR. Les P1 suivent la date où l'étiquette a été posée.
- **L'écart de la v0.29.0** (843 contre 798) vient probablement des issues du contributeur, masquées par GitHub ce jour-là et visibles aujourd'hui. Ce n'est pas prouvé.
- **À méthode égale, de la v0.29.0 à la v0.32.0** : 193 issues et 101 bugs de moins. 123 issues ont été créées, 316 fermées.
- **Répartition à la v0.32.0** : P1 3, P2 72, P3 297, P4 224, et 54 sans priorité. 347 issues n'ont pas de milestone.
- **P1 ouverts** : #2348 et #1851, au milestone v0.32.1 ; #1385 (sqlx 0.8 → 0.9), reclassée P1 le 29 décembre, sans milestone.

## Ce qui a marché

- **Les bugs baissent nettement**, et chaque release tient l'objectif « moins d'issues ouvertes qu'au tag précédent ».
- **Écrire d'abord, compiler ensuite.** Les stories de l'Epic 120 ont été écrites et relues en parallèle, puis compilées et testées dans une seule file sur le serveur d'exécution.
- **Les revues d'intégration trouvent ce que les gates ne voient pas.** Pour la v0.31.0, une fusion avait rétabli au manuel un texte d'avant la v0.30.0, sans conflit.
- **Aucun rouge classé sans preuve** : chacun a été rejoué au calme avant d'être dit étranger au code.
- **Le canal avec l'agent du contributeur** : quatre PR entrées dans une même release, conflits résolus sur la branche de release.
- **Le milestone, le corps de la PR et les issues fermées concordent** : 92 issues contrôlées pour la v0.32.0.

## Ce qui a coûté

- **Des conseils faux, au manuel et à l'écran, trouvés après coup.** Le 29 décembre, la réécriture des chapitres a montré que des messages du rapprochement conseillaient un mauvais geste : l'un peut faire payer deux fois une facture (#2348), un autre laisse un solde de banque faux (#2349), deux autres disent de rejeter une transaction sans dire quand c'est juste (#2350). La fiche de correction a pris quatre validations : chaque version qui conseillait un geste en contenait un faux. La solution retenue : l'écran dit le fait, le manuel porte le tableau des gestes, et un test joue chaque ligne.
- **Des boucles de revue longues sur du texte.** Les chapitres 77-20 et 77-21 sont allés au plafond de huit passes ; une même procédure y a été corrigée trois fois, puis retirée. Pour #2302, six passes de revue : aucun défaut de code après la première, tous les autres dans la consigne écrite pour l'utilisateur. Même recyclage sur 119-5, 120-1 et 120-4a, clos chaque fois par la variante la plus simple.
- **Des fiches trop larges** : 120-5, 120-6 et 120-7 ont été coupées à la validation, non au kickoff.
- **Cinq rouges E2E par surcharge** au gate final de la v0.32.0 : un autre gate avait été relancé sur l'autre voie pendant l'E2E. Rejoués au calme, 36 tests sur 36 sont verts.
- **Une attente inutile, deux fois.** La PR de la v0.31.0 était verte à 3 h 35 et a été fusionnée à 14 h 09. Celle de la v0.32.0 était verte à 10 h 34, mais datée du lendemain, et l'accord donné d'avance ne valait qu'à partir du 30. Changer la date a relancé toute la CI pour trois lignes et six PDF : 1 h 42, puis 2 h 39.
- **Une CI proche de sa limite.** Le job Backend a duré de 1 h 23 à 2 h 39, pour une limite de trois heures. Il restait 21 minutes. Au-delà, le job est annulé et la fusion bloquée.
- **Du temps de compilation perdu** : `cargo nextest run -E 'binary(x)'` compile tous les binaires de test ; `--test x` n'en compile qu'un.
- **Deux collisions de fichiers temporaires** entre agents le 29 décembre, dont un script de mutation écrasé entre la 80-3 et le correctif de #1828.

## Actions

| | Action | Porteur | Place |
|---|---|---|---|
| D1 | Un message d'écran ou un chapitre ne conseille un geste comptable que si un test l'a joué ; sinon, il dit seulement le fait | orchestrateur | fiche #2348 (v0.32.1), puis règle au `CLAUDE.md` si le Project Lead l'approuve |
| D2 | Dater la PR de release du jour où la CI doit finir, et demander un accord d'avance sans date de début | orchestrateur | PR de la v0.32.1 |
| D3 | Rendre de la marge au job Backend : relever la limite ou le partager en deux | Project Lead décide, orchestrateur exécute | avant la PR de la v0.33.0 |
| D4 | Ne rien lancer sur l'autre voie pendant l'E2E complet d'une release | orchestrateur | gate de la v0.32.1 ; `docs/testing.md` § *Les places de gate* ensuite |
| D5 | Au premier recyclage d'un texte, retirer ou renvoyer au lieu de corriger une nouvelle fois | orchestrateur | chapitres de l'Epic 77 |
| D6 | Compter les modules de chaque story au kickoff, et la couper là | orchestrateur | kickoffs de l'Epic 72 et de l'Epic 128 |
| D7 | Employer `--test x` au lieu de `-E 'binary(x)'` au gate ciblé | orchestrateur | prompts des agents dès maintenant ; `CLAUDE.md` si le Project Lead l'approuve |
| D8 | Donner à chaque agent son sous-dossier de travail temporaire | orchestrateur | `docs/agents-orchestration.md` § 2.1, dans la même PR que ce bilan |
| D9 | Donner une release à #1385 | Project Lead | milestones, avant la v0.32.1 |
| D10 | Passer les Epics 113 et 114 à `done` | orchestrateur, sur accord | `sprint-status.yaml` |
