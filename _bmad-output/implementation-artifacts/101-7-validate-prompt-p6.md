# 101-7 — validation P6 (Sonnet, contexte frais)

Lecture seule : n'écris aucun fichier hors du rapport, ni commit, ni push ; ne lance ni `scripts/prepare-release.sh`, ni `sqlx migrate`, ni aucun script mutant, ni `gh` en écriture (lecture `gh issue view` permise).

Dépôt : `/home/gcorbaz/devel/kesh-101-7` (branche `story/101-7-solde-dette-epic`, partie de `epic/101-corrections-0270`). Règles : `CLAUDE.md` (font foi : story de solde, LOW, une issue par problème, toute règle visible au manuel).

Objet : la fiche `_bmad-output/implementation-artifacts/101-7-solde-dette-epic.md`. Valide-la comme `bmad-create-story validate`.

Axes :
1. **Chaque issue retenue** : relue sur GitHub (`gh issue view N`) et au code actuel ; encore vraie ? déjà couverte (issue, commit, code) ? dans le périmètre d'une story de solde (dette des stories de l'Epic 101, plafond du kickoff, fichier d'epic `_bmad-output/planning-artifacts/`) ? pas réservée à un autre epic ?
2. **Chaque site cité** (fichier:ligne, test, clé i18n) existe tel que dit.
3. **Tâches et AC** exécutables sans deviner ; tests prévus qui rougissent sans le correctif (mutation nommée) ; gates.
4. **Manuel** : si une issue touche un comportement visible, la règle figure-t-elle dans la tâche « manuel » ? Manuel lu, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`.
5. **Règle des cinq modules** et recoupements avec les autres stories de l'Epic 101 et les epics ouverts (98/100, 70, 80).

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-7/validation-P6.md` — findings CRITICAL/HIGH/MEDIUM/LOW avec preuve et correctif proposé, puis les **axes exercés et non exercés** (sans cette liste, la passe ne compte pas).
6. **Les remédiations des P1 à P5** (rapports `validation-P1.md` à `validation-P5.md` ; décision de Guy du 2026-12-10 : #1966 réduite au seul `runs-on` du même dossier, Change Log) : justes, complètes, sans défaut né d'elles ? #1499 et #1930 sorties proprement (aucune tâche, AC, test ni grep qui en dépende) ? Chaque mutation de #1989 vise-t-elle son site, la ligne citée rougissant la première ?
