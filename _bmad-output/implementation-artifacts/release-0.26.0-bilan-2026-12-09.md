# Bilan de la release v0.26.0 — 2026-12-09

Bilan court, à la place de quatre rétrospectives : les Epics 94, 96 et 98 ont été **réduits** à la coupure, et leurs stories non closes sont parties vers la v0.27.0. Seul l'Epic 95 se clôt en entier. Une rétrospective complète par epic reste possible à la demande du Project Lead (page de décision de l'après-release).

## Ce qui est parti

- **Tag `v0.26.0`**, PR de release #1996 (squash). Aucune migration : `kesh_version_min_required` reste à 0.17.6.
- **NAS** : `kesh-famille` et `kesh-dubarde` sont passés en 0.26.0 le 2026-12-09, après sauvegarde. `/health` rend `0.26.0` et `db: true` sur les deux installations.
- **Epics** : 94 (nettoyage, 8 stories), 95 (accueil, 5 stories), 96 (corrections, 8 stories), 98 (socle de l'interface, 3 stories), plus des chapitres de l'Epic 77 (manuels en langage clair), qui entrent dans `main` au fil de l'eau.
- **Issues** : 85 livrées et fermées par la PR. Le milestone v0.26.0 est clos à 0 issue ouverte.

## Ce qui a marché

- **Deux files de gate** sur le serveur d'exécution (`.file-a.lock`, `.file-b.lock`) : deux branches ont pu attendre leur gate complet sans s'enchaîner derrière une seule file.
- **La réduction des epics à la coupure** (règle du 2026-11-18) a tenu la date : 94-2, 94-3b, 94-9, 96-2, 96-3, 96-5 et 98-4 à 98-8 sont sorties vers la v0.27.0, sans retarder la release.
- **Les « Contrôles » de la PR de release** (têtes de gate, d'E2E et de CI distinctes, chacune justifiée) ont permis de fusionner sans rejouer de gate.
- **Une écriture GitHub par minute**, sans restriction du compte.

## Ce qui a coûté

- **La date de la release.** Elle a d'abord été écrite au 2026-12-11, la date du milestone, puis corrigée au 2026-12-09 dans une seconde branche (`chore/date-v0.26.0`). Le milestone donne une échéance, non la date du tag.
- **La boucle de revue de la 98-4** (sortie vers la v0.27.0) : P1, P2, puis P3 ciblée, avec une erreur d'attribution de modèle à la P1, déclarée au Change Log de la fiche.
- **Les stories qui attendent un autre epic.** 94-3b, 96-2 et 96-3 dépendent des Epics 81 à 83 (TVA, Beat) ou de l'Epic 70 ; 95-3 a été déplacée. Elles n'ont plus d'epic d'accueil depuis la réduction de leur epic (voir les actions).
- **`sprint-status.yaml` de `main` est resté en retard après le tag** : les Epics 94, 95, 96 et 98 y étaient encore `ready-for-release`. C'est corrigé par la PR de cet après-release.

## Actions

1. **Dater la release au tag.** Le CHANGELOG et `\keshReleaseDate` s'écrivent le jour du tag ; le milestone n'en donne que l'échéance. Point de contrôle à ajouter à la liste de la release.
2. **Ranger les stories orphelines.** 94-2, 94-3b, 94-9, 96-2, 96-3 et 96-5 ont besoin d'un epic d'accueil, à proposer au Project Lead (page de décision).
3. **Passer les epics à `done` dans `main` au tag.** C'est une étape de l'après-release, faite ici pour la v0.26.0.

## Décompte au tag

Recompté depuis GitHub (`createdAt`/`closedAt` reconstitués à la date du tag) dans `kesh-gate-logs/apres-release-0.26.0/issues-proposition.md`, puis reporté au journal du dossier de projet.
