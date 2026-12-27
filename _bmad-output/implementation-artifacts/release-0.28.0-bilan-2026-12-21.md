# Bilan de la release v0.28.0 — 2026-12-21

Bilan court. La v0.28.0 est une release `b` : elle ne porte aucune migration, mais elle change le contrat de l'API (sept points ⚠️ en tête des notes). Elle réunit deux epics de corrections, la partie close d'un epic de fonctionnalité et la PR d'un contributeur. Les rétrospectives des Epics 108 et 110 restent facultatives : elles sont proposées au Project Lead sur la page de décision.

## Ce qui est parti

- **Tag `v0.28.0`** sur le squash `dfe375e20` de la PR de release #2196, posé dans la nuit du 2026-12-20 au 21 sur mandat explicite du Project Lead (« fusion, tag et image si tout est vert »). L'image `gcorbaz/kesh:0.28.0` est publiée par `release.yml` ; le smoke du workflow rend `status=ok, db=true, version=0.28.0`. `kesh_version_min_required` reste à 0.17.6.
- **Epic 108** (corrections, huit stories) et **Epic 110** (corrections, dix stories, story de solde comprise).
- **Epic 72, partie close** : référence QR typée au rapprochement (72-0), compte d'un client par l'API (72-1), client qui reste client (72-6a, 72-6b). L'écran du compte client et la répartition d'un paiement (72-2 à 72-5, 72-7) restent à venir.
- **PR #2185 d'un contributeur** : l'escompte et la perte codés au décompte de TVA (#2167, #2168).
- **Issues fermées par la release** : 44 (42 du milestone, plus #2152 et #2192). Les cinq non traitées sont passées au milestone v0.29.0 (#2053, #2084, #2085, #2086, #2092) ; le milestone v0.28.0 est clos à 0 issue ouverte.
- **PDF joints à la release** : manuels utilisateur et administrateur, brochures FR et EN, fiche technique FR et datasheet EN.
- **NAS** : en 0.27.0 au moment de ce bilan. La mise à jour revient au Project Lead : release sans migration, remplacer l'image suffit, retour par l'image précédente.

## Décompte au tag

Lecture du 2026-12-21 vers 1 h, sur toutes les issues ouvertes visibles par l'API : **850 ouvertes** (905 au tag v0.27.0, soit −55), **283 bugs** (332), **P1 : 0**, P2 : 62, P3 : 380, P4 : 348. L'objectif « moins d'issues ouvertes qu'au tag précédent » est tenu.

## Ce qui a marché

- **Les deux P1 ouverts sont partis avec la release qui suivait**, #2167 (contributeur) et #936.
- **Une intégration à quatre branches sans conflit de code** : un seul conflit de texte (annexe du manuel), résolu en gardant les deux. La revue du code d'intégration a convergé en quatre passes (Sonnet, Opus, Sonnet, Haiku ciblée), sans constat au-dessus de LOW à la dernière.
- **La recette de montée a trouvé un trou de sa propre couverture** : elle refusait une table vide (`vat_returns`). Elle peuple désormais un décompte de TVA de l'année précédente, par l'API seule, et son test est découpé en trois parties qui tiennent dans l'enveloppe de la CI (#2152).
- **Les échecs E2E hors liste ont été prouvés avant d'être classés** : la spec de la fiche de contact attendait un ancien repère (le test, non l'écran, était faux) ; `supplier-internal-number.spec.ts:142` est un défaut du test, lu au code, rejoué 45 fois sans échec et tracé en KF-076 (#2195).
- **La date de la release est celle du tag** (action 1 du bilan de la v0.26.1) : recalée avant la fusion, au CHANGELOG, à `\keshReleaseDate` et au `CLAUDE.md`, PDF régénérés.

## Ce qui a coûté

- **Un redémarrage de la station pendant l'intégration** : les gates en cours sur le serveur d'exécution ont été relevés puis relancés, au prix d'une demi-soirée.
- **Le registre du courrier avec l'agent du contributeur n'était plus tenu depuis le 2026-12-11**. Aucun message n'est resté sans réponse, mais la relève reposait sur la seule lecture des fils. Il est remis à jour.
- **Les attentes sur les gates du serveur** ont tenu, mais le premier relevé d'un E2E du serveur a pris pour « historique » un échec qui avait une autre cause : l'historique d'un test ne prouve rien tant qu'on n'a pas comparé les messages d'erreur.

## Actions

1. **Comparer le message d'erreur, pas seulement le nom du test**, avant de dire qu'un échec E2E est déjà connu.
2. **Tenir le registre du courrier à chaque relève**, y compris quand le fil ne demande pas de réponse.
3. **KF-076 (#2195)** : corriger l'attente du test du tri dans l'Epic 112 ou une story de nettoyage.
