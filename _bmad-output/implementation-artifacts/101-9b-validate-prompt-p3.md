# 101-9b — prompt de la validation P3 (passe complète, Opus, contexte frais)

Suis le prompt de la P2 (`101-9b-validate-prompt-p2.md`, même dossier) : dépôt, lectures, interdits, décisions, huit axes et complément. Ton rapport s'appelle `validation-P3-9b.md`. Les rapports `validation-P1-9b.md` et `validation-P2-9b.md` se lisent APRÈS ta propre lecture.

## Complément de la passe 3

Décisions de Guy du 2026-12-11 après-midi, qui font foi et remplacent ce qui diffère :
- **Q-m (option 2)** : la fenêtre enchaîne EN UN CLIC le règlement partiel (`POST /invoices/{id}/settlements`), le rattachement du mouvement (`GET …/link-candidates` puis `POST …/link`) et le solde en perte (`write-off` `bad_debt`), sans calcul comptable neuf. Le report au compte client est une évolution future (#2055), hors périmètre.
- **Q-j** : aucun compte proposé quand un paiement groupé paie moins (« on devrait savoir quelle facture est payée par quel paiement »).
- **Q-k** : une ligne marquée bloque « Accepter » (fiche 9c).
- **Q-l** : `unpaidReminderFees` ajouté à la proposition candidate, champ facultatif, sans rupture.

Axes supplémentaires : (a) l'enchaînement à trois appels — échec à chaque étape, reprise à la main, double clic, version de la facture, droits du rôle Comptable, et la prétendue non-rejouabilité de chaque route (lis le code cité : `invoice_settlements_write.rs:139-163`, `reconciliation_link.rs:382` et `:443`, et la route du solde) ; (b) la remédiation `48a17ce93` a-t-elle introduit un défaut neuf (recyclage) ? Dis-le finding par finding ; (c) la question Q-n (refus serveur du moins-payé) reste ouverte : ne la tranche pas, dis seulement si la fiche tient sans elle.
