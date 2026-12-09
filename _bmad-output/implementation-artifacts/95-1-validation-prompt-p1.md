# Story 95-1 — validation de la fiche, P1 (passe complète)

- **Modèle : Opus.** Contexte frais. Lecture adversariale de `95-1-accueil-ecart-releve-manuel.md` contre le code de la branche `epic/95-tableau-de-bord` et contre `origin/main` (v0.25.1).
- **Décisions de Guy, à ne pas rejuger** : D1 et D2 (voie A : les deux soldes facultatifs, les deux ou aucun).
- **Interdits** : n'écrire que le rapport demandé ; ni `git commit`, `push`, `checkout`, `stash`, ni `cargo`, `npm`, `make`, ni `scripts/prepare-release.sh` ou autre script qui écrit ; aucun sous-agent ; aucune écriture sur GitHub.

## Axes

1. **Prémisses** : chaque fichier, ligne et affirmation de § *Ce qui se lit au code* (choix du relevé de référence, K3, relevé précédent, saisie qui exige les soldes).
2. **Lecteurs de `opening_balance` et `closing_balance`** : inventaire clos de tous les lecteurs (Rust, SQL, TypeScript, exports, `.keshbackup`, MCP, rapports), y compris ceux qui supposent une valeur pour un relevé de source manuelle. Chacun est traité, ou dit sans effet avec la preuve.
3. **Doublons et empreinte** : un relevé sans soldes change-t-il les octets canoniques, l'empreinte, la détection de doublon ou de chevauchement ? Deux relevés sans soldes de même période ?
4. **API** : `computedClosingBalance` nullable est-il un ajout ou une rupture au sens de `CLAUDE.md` § *Versions de l'API* (`c` ou `b`, ⚠️ ou non) ? Champ absent, `null`, chaîne vide : le contrat est-il dit pour chacun ?
5. **Critères et tests** : chaque AC est vérifiable, chacun a un test qui rougit avant le correctif ; pas d'AC sans tâche ni de tâche sans AC.
6. **Manuel** (`docs/manual/fr/chapitres/`, PDF aplatis par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : toutes les phrases que la story rend fausses, et toute règle visible nouvelle (refus du solde isolé, équilibre non contrôlé, 0 est un solde, relevé ignoré par l'accueil et par la préparation de clôture).
7. **Interactions** avec les stories 95-5 et 95-6 (même accueil, branches non encore fusionnées) et avec les epics 82 à 84 du contributeur.
8. **Périmètre** : borne de cinq modules, cas rares écrits et non codés, une seule issue.

## Forme

Décompte C/H/M/L ; chaque finding cite la ligne lue et son correctif ; MEDIUM ou plus exige une conséquence réelle prouvée. Liste des axes **exercés et non exercés**, obligatoire même à 0 finding.
