# Bilan de la release v0.26.1 — 2026-12-12

Bilan court : la v0.26.1 est une release de correction (`c`) qui porte un seul epic, le 102 (correctifs), plus des chapitres de l'Epic 77 déjà entrés dans `main`. La rétrospective de l'Epic 102 reste facultative (`epic-102-retrospective: optional`).

## Ce qui est parti

- **Tag `v0.26.1`** sur le squash `550077842` de la PR de release #2059 ; image `gcorbaz/kesh:0.26.1` et `:latest` publiées par `release.yml` (smoke `/health` du workflow vert). Aucune migration : `kesh_version_min_required` reste à 0.17.6.
- **Epic 102** (quatre stories) : rappel manuel daté du jour entre minuit et 1 h (#2042), messages du Comptable sur le compte de facturation (#1924), refus de réinitialisation d'une démonstration (#1961), avis de restauration au manuel d'administration (#2045, P1).
- **Issues fermées par la release** : 4. Le milestone v0.26.1 est clos à 0 issue ouverte.
- **PDF joints à la release** : manuels utilisateur et administrateur, brochures FR et EN, fiche technique FR et datasheet EN (identiques octet pour octet à ceux du tag pour les quatre versionnés).
- **NAS** : encore en 0.26.0 au moment de ce bilan ; la mise à jour revient au Project Lead (release `c` : remplacer l'image suffit).

## Ce qui a marché

- **La release est partie avant la date prévue** (mandat de Guy : « si tu es prêt avant lundi, tu peux la créer avant »), sans gate rejoué : gate complet et E2E sur la tête réelle de la branche, CI verte.
- **La P1 #2045** a été traitée dans la release qui suivait son ouverture.
- **Les échecs E2E hors liste** ont été prouvés avant d'être classés (`fx-entries.spec.ts:457`, rouge sur des branches au code de `main` depuis le 2026-12-02), puis tracés en KF-070 (#2058).

## Ce qui a coûté

- **La date de la release, encore.** Le CHANGELOG, `CLAUDE.md` et `\keshReleaseDate` portaient 2026-12-15, l'échéance du milestone, et non le jour du tag (2026-12-12). C'est la même erreur qu'à la v0.26.0 : l'action 1 de son bilan (« dater la release au tag ») n'a pas été appliquée, car le geste n'a été écrit dans aucune liste de contrôle. Le CHANGELOG et `CLAUDE.md` sont corrigés par la PR de cet après-release ; `\keshReleaseDate` et les PDF publiés gardent 2026-12-15 (correction proposée au Project Lead).
- **Les décomptes d'issues de la PR de release étaient sur deux bases.** Les 56 issues du compte `@agentizedbeat`, masquées par GitHub du 2026-11-23 au 2026-12-12, étaient comptées selon les jours dans le total ou non : 849 au tag v0.26.0 avec elles, 791 sans elles (journal du 2026-12-09). La correction écrite dans le corps de la PR (« 809/876 remplacés ») mêlait les deux bases. Le décompte ci-dessous donne les deux.
- **Deux numéros de KF attribués deux fois** (KF-064 à KF-067), pour la même raison : nos quatre issues sont renumérotées KF-071 à KF-074 ; le contributeur garde les siennes.

## Actions

1. **Dater la release au tag, par une ligne de la liste de contrôle de la release** (PR de release : « CHANGELOG, `\keshReleaseDate` et CLAUDE.md portent le jour du tag »), et non par la seule mémoire du bilan précédent.
2. **Compter les issues sur une seule base**, toutes les issues ouvertes visibles par l'API, en le disant ; une issue masquée par GitHub se compte avec la note.
3. **Lire le numéro de KF libre en comptant les issues masquées** : quand un compte contributeur est restreint, demander à son agent ses derniers numéros avant d'en attribuer un.

## Décompte au tag (2026-12-12 09:58 UTC, reconstitué depuis `createdAt`/`closedAt`)

| | Toutes | Sans les 56 de `@agentizedbeat` |
|---|---|---|
| Issues ouvertes au tag v0.26.0 | 847 | 791 |
| Issues ouvertes au tag v0.26.1 | 865 | 809 |
| Écart | +18 | +18 |
| Bugs (`bug` ou `known-failure`) | 302 | 302 |
| P1 / P2 / P3 / P4 | 1 / 74 / 389 / 345 | 1 / 74 / 389 / 345 |

Les 56 issues du contributeur ne portent ni label de priorité ni `bug` ; il les passe en revue lui-même (demande du 2026-12-12). Le P1 ouvert est #2050 (v0.27.0, avec sa migration). L'objectif « moins d'issues qu'au tag précédent » n'est pas tenu : +18, surtout les issues ouvertes par les kickoffs et revues des Epics 100, 101 et 103 et les trois défauts au clavier de la story de solde 98-8, alors que les corrections prêtes (Epics 100 et 101) partent avec la v0.27.0.
