# Validation P4 de la fiche 77-14 — passe ciblée

Contexte frais, Sonnet, lecture seule. Périmètre : le seul commit de la remédiation de la P3.

Lentille unique : chaque phrase changée est-elle vraie au code, pour **tous** les types d'entité du journal
(`ENTITY_TYPES`, `crates/kesh-api/src/audit_labels.rs`), et praticable par un utilisateur à l'écran ?

1. R009 : filtrer par type et par période, repérer la ligne, reprendre le numéro de la colonne *N°*
   (`frontend/src/routes/(app)/audit-log/+page.svelte`) : le geste marche-t-il, filtre *N° d'entité* compris ?
2. R001, R012, R020 et l'inventaire : « ce que l'opération vise », sans reste de « pièce » qui contredise.
3. Renvoi à `securite.tex` (« n'est pas encore complète ») et sections du guide de rédaction citées (§ 6, § 15).
4. Propagation : aucun reste de « l'adresse de sa page » hors du Change Log.

Findings avec fichier et ligne ; MEDIUM ou plus seulement avec une conséquence réelle prouvée. Axes exercés et non
exercés obligatoires, même à 0 finding. Aucune écriture, aucun `gh`, ni cargo, ni npm, ni make, ni docker.
