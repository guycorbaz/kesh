# 101-9b — prompt de la validation P4 (passe complète, Sonnet, contexte frais)

Suis le prompt de la P3 (`101-9b-validate-prompt-p3.md`, même dossier, qui renvoie à celui de la P2) : dépôt, lectures, interdits, décisions et axes. Ton rapport s'appelle `validation-P4-9b.md`. Les rapports `validation-P1-9b.md` à `validation-P3-9b.md` se lisent APRÈS ta propre lecture.

## Complément de la passe 4

Décisions de Guy du 2026-12-11 soir, qui font foi :
- **M1 de P3 (premier recyclage, variante simple)** : au clic, la fenêtre relit la facture et refuse sans rien écrire si le reste dû relu diffère de celui affiché ; aucune garantie de « double paiement écarté au serveur » ; la course de deux onglets quasi simultanés est un angle mort écrit, non codé.
- **Q-n** : aucun refus serveur du moins-payé ; limite écrite au manuel.

Axes supplémentaires : (a) la relecture au clic tient-elle au code (forme et précision de `amountDue` du `GET /invoices/{id}` contre le montant affiché, valeurs nulles ou illisibles, arrondi) et ferme-t-elle vraiment le second clic après une réponse perdue et l'onglet périmé ? (b) le message `NOT_PENDING` et la reprise par « Annuler un règlement » (`facturation.tex:865`) sont-ils justes au code ? (c) la remédiation `b3d30527e` a-t-elle introduit un défaut neuf (recyclage) ? Dis-le finding par finding. (d) Plus aucune phrase ne promet ce que le code ne fait pas (fiche et R1242).

Contrôle d'absence : `grep -nF "motif"` simple, jamais de grep avec un contexte borné obligatoire.
