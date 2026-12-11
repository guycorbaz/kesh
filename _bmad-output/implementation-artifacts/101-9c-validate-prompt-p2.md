# 101-9c — prompt de la validation P2 (passe complète, Opus, contexte frais)

Suis le prompt de la P1 (`101-9c-validate-prompt-p1.md`, même dossier) : dépôt, lectures, interdits, décisions et axes. Ton rapport s'appelle `validation-P2-9c.md`. Le rapport `validation-P1-9c.md` se lit APRÈS ta propre lecture.

## Complément de la passe 2

Décisions de Guy du 2026-12-11 après-midi, qui font foi et remplacent ce qui diffère :
- **Q-k** : une ligne marquée (écart non traité ou cas litigieux) BLOQUE « Accepter » — « on ne doit pas pouvoir accepter un cas litigieux ou qui n'a pas été traité ». Cela remplace la recommandation antérieure (« Accepter » actif, ligne refusée, gardée cochée).
- **Q-l** : `unpaidReminderFees` ajouté à la proposition candidate, `"0.00"` ou `null`, sans rupture.
- **Q-j** : aucun compte proposé pour un paiement groupé en moins (fiche 9b).
- **Q-m** : le panneau de la 9b enchaîne règlement, rattachement et perte en un clic.

Axes supplémentaires : (a) le blocage : toutes les voies vers l'acceptation (bouton, raccourci clavier, « tout accepter », sélection après `load()`, course entre traitement et clic), accessibilité de l'explication, *Rejeter* non bloqué ; (b) la défense dans `onAccept` est-elle testée par une mutation qui rougirait ? (c) la remédiation `48a17ce93` a-t-elle introduit un défaut neuf (recyclage) ? Dis-le finding par finding ; (d) Q-n (refus serveur) reste ouverte : ne la tranche pas, dis si la fiche tient sans elle.
