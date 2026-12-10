# 101-1 — validation P7, passe ciblée (Sonnet, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni script mutant, ni `cargo`/`npm`, rien sur GitHub.

Objet : **le seul commit `e7d187e45`** (remédiation de la P6) de la fiche `/home/gcorbaz/devel/kesh-101-1/_bmad-output/implementation-artifacts/101-1-pain001-schema-six.md`. Diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-1/diff-p7-ciblee.patch`. Rapport précédent : `validation-P6-ciblee.md` du même dossier.

Décisions de Guy du 2026-12-10 (ne se rediscutent pas) : refus du compte non suisse ou du QR-IBAN **à la création du lot seulement** ; règle 3 du manuel avec la phrase « Si votre banque refuse le fichier, un administrateur annule le lot depuis sa fiche en attestant que les paiements ont été rejetés ».

Une seule lentille : **le critère de la règle 3 (« fichier gardé à l'ancienne identification »), tel que réécrit dans la règle 3, la note de version et D3, est-il exact au code prescrit (repli du générateur, fichier figé au premier téléchargement, `download_pain001`) et compréhensible pour un utilisateur, sans défaut neuf ?** Et T2 (variantes que le type admet).
Tout finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-1/validation-P7-ciblee.md` — findings C/H/M/L avec preuve, puis **axes exercés et non exercés**.
