# 101-9c — prompt de la validation P3 (passe complète, Sonnet, contexte frais)

Suis le prompt de la P2 (`101-9c-validate-prompt-p2.md`, même dossier, qui renvoie à celui de la P1) : dépôt, lectures, interdits, décisions et axes. Ton rapport s'appelle `validation-P3-9c.md`. Les rapports `validation-P1-9c.md` et `validation-P2-9c.md` se lisent APRÈS ta propre lecture.

## Complément de la passe 3

Décisions de Guy du 2026-12-11 soir, qui font foi :
- **M1 de P2 (premier recyclage, variante simple)** : « Accepter » grisé seul, sur le patron exact de `selectionHasUnmatched` (garde de tête dans `onAccept`, `throw` en dernier rempart) ; plus de défense par ligne, plus de code `GAP_UNTREATED`.
- **M2 de P2** : la sélection se vide à chaque `load()` ; aucune promesse contraire.
- **Q-n** : aucun refus serveur ; une clé d'API ou un script peut accepter un moins-payé en règlement partiel (livres justes) ; limite écrite au manuel.

Axes supplémentaires : (a) toutes les voies vers l'acceptation restent fermées sans la défense retirée ; la mutation M14 rougit-elle ? (b) accessibilité : la fiche suit-elle exactement le patron de l'indication sœur (pas d'`aria-describedby` au code, région `role="status"`) ? (c) la remédiation `b3d30527e` a-t-elle introduit un défaut neuf (recyclage) ? Dis-le finding par finding. (d) Plus aucune phrase ne promet ce que le code ne fait pas (fiche, R1237, R1239).

Contrôle d'absence : `grep -nF "motif"` simple, jamais de grep avec un contexte borné obligatoire.
