# 100-1 — prompt de la validation P6, passe ciblée (Haiku, contexte frais)

Dépôt : le worktree de la story (branche story/100-1-plan-comptable-imprimable). Lecture seule : tu n'écris que ton rapport `validation-P6-ciblee-100-1.md` dans le dossier des rapports qu'on te donne. Interdits : aucune modification du dépôt, aucun commit, aucune commande git qui écrit (ni fetch), aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh` ni aucun script mutant, ni docker, ni compilation, jamais pkill/killall.

**Une seule lentille, sur le seul commit `a001731f7`** (remédiation de la validation P5, par l’orchestrateur) : le diff aplati est dans le dossier des rapports, `diff-a001731f7.diff`. Lis aussi les rapports `validation-P3-100-1.md` , `validation-P4-ciblee-100-1.md` et `validation-P5-ciblee-100-1.md` et la fiche `_bmad-output/implementation-artifacts/100-1-plan-comptable-imprimable.md` pour le contexte.

Lentille : **chaque correction du commit est-elle juste au code, complète dans la fiche, et n'introduit-elle pas de contradiction neuve ?** En particulier :
1. Q5 (pied « page X / Y » en français, celui de `finalize`) : plus aucune phrase de la fiche ne dit un pied localisé ou propre au plan (`grep -nF "pied"` sur la fiche, sortie copiée).
2. Le retrait du test U+2068/U+2069 : la justification (lopdf `encode_text`, `texte_pdf` octet par octet) tient-elle au code ? La garantie restante (clés sans argument) est-elle contrôlée par une tâche ?
3. Les références nouvellement citées existent : `csv.rs:645-655`, `csv.rs:930`, `routes/invoices.rs:1661-1665`, `reports.rs:1180`, `services_motif.rs` (garde `ac10_vii`, `assert_eq!(corps.len(), 9)`) — vérifie chacune par `grep -nF` ou lecture, sortie copiée.
4. Le test de langue redéfini (L4) peut-il rougir, et ne rougit-il pas à tort ?
5. Toute règle visible touchée par le commit figure à la tâche du manuel.

Pour tout finding CRITICAL ou HIGH qui affirme une absence, la preuve `grep -nF` est obligatoire. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête ; liste des axes exercés et non exercés.

Points propres à cette passe : (a) plus aucune phrase de la fiche, hors Change Log historique, ne prescrit un test d'absence de U+2068/U+2069 (`grep -nF "2068"` sur la fiche, sortie copiée en entier, ligne par ligne) ; (b) la mutation 12 est cohérente avec la garde de T3 ; (c) l'annotation de l'entrée P4 respecte § Recompter (annotation datée, pas de réécriture).
