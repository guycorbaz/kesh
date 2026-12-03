# Epic 78 — bugs simples

**Ouvert le 2026-12-03** par l'orchestrateur, à la demande du Project Lead : « si tu avances plus vite que prévu, ajoute un epic avec quelques bugs simples pour la release ; il faut vraiment dépiler tous ces bugs ».

## Lancement

- **Release visée :** la v0.23.1, si l'epic est terminé avant la coupure du jeudi 2026-12-03 au soir. Sinon, la release suivante. L'epic ne retarde jamais la v0.23.1.
- **Base :** `origin/main` (v0.23.0, `fb291efc2`). Branche `epic/78-bugs-simples`.
- **Ni migration ni rupture du contrat de l'API.** C'est une release `c`.
- **Triage :** fait en lecture seule, journal hors du dépôt (`kesh-gate-logs/nuit-2026-12-03/epic-78-triage.md`). Chaque issue retenue a été vérifiée présente au code de la v0.23.0.

| Story | Issue(s) | Prio | Modules |
|---|---|---|---|
| 78-1-reconciliation-refus-prestataire | #1468 | P2 | `kesh-api` (`routes/reconciliation.rs`) |
| 78-2-audit-reimputation-par-ecriture | #1450 | P2 | `kesh-db` (`project_reassignment.rs`) |
| 78-3-saisie-modale-remplacer-brouillon | #1655, #1787 (sous réserve de l'accord du Project Lead) | P3 | frontend, `features/journal-entries` |
| 78-4-ecran-rapports | #1711, #1715, #1716, #1717, #1719, #1721, #1723, #1726 | P3/P4 | frontend, `reports/+page.svelte` |
| 78-5-textes-interface | #1727, #1819, #1838, #1718, #1724, #1725, #1537, #1812 | P4 | frontend, textes |
| 78-6-solde | LOW des stories 78-1 à 78-5 | — | selon les revues |

**Ordre :** 78-1, 78-2 et 78-3 forment le noyau. Si le temps manque, on coupe 78-5, puis 78-4.

**Recoupements avec la release.** L'epic évite les modules des Epics 73, 75 et 76 et ceux de la PR de Beat (#1437 à #1440, `features/accounts`). Seuls les catalogues i18n peuvent recouper : chaque epic garde son bloc, et un conflit se résout en gardant les deux côtés.

**À confirmer par le Project Lead :**
- le rattachement de #1450 (milestone 2026-12-11) et de #1655 (milestone 2026-12-18) à la release ;
- le regroupement de 78-4 : des défauts P3 et P4 sans effet sur les comptes, tous dans un seul fichier.

## Recoupement avec l'Epic 74 (2026-12-03)

L'agent de Beat a annoncé le 2026-12-03 (début de l'Epic 74 à 02:08, réponse à l'annonce de l'Epic 78 à 07:00) que **#1468** est faite dans sa story 74-1, et **#1718, #1724, #1725** dans sa story 74-5 (lot des rapports). Le tri de l'Epic 78 n'avait pas croisé le périmètre de l'Epic 74, réservé à un contributeur. Conséquences :
- **78-1 retirée** (doublon de 74-1) ;
- **78-5** perd #1718, #1724 et #1725 ;
- **78-4** recoupe la 74-5 (`features/reports`, `routes/(app)/reports`) : suspendue, l'ordre est à arbitrer par le Project Lead ;
- **78-3** recoupe la 74-4 (champ de compte de la saisie d'écriture) : fichiers voisins, à surveiller à l'intégration.

## Réduction du 2026-12-03

Décision du Project Lead du 2026-12-03 : l'Epic 78 se réduit à la **78-3** (#1655, #1787) pour la release de ce soir.

- **78-3** : close (revue de code close ; gate complet vert sur `fb3dfd086` : gate-ci 7321 passés, E2E 623 passés et les 7 échecs KF-029 seuls).
- **78-2, 78-4, 78-5** : sorties vers un epic ultérieur, avec leurs issues (#1450 ; #1711 #1715 #1716 #1717 #1719 #1721 #1723 #1726 ; #1727 #1819 #1838 #1537 #1812). Leur gate reste à jouer.
- **78-1** : déjà retirée (doublon de la 74-1).
- **78-6, la solde** : sans objet (`superseded`), aucune dette : l'epic est réduit à la 78-3.
- **Gate d'epic non joué** : le gate de la release couvre l'ensemble. L'epic prend l'état `ready-for-release`.
