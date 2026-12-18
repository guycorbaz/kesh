# 101-1 — validation P6, passe ciblée (Haiku, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni script mutant, ni `cargo`/`npm`, rien sur GitHub.

Objet : **le seul commit `9f991d221`** (lot des LOW de la P5) de la fiche `/home/gcorbaz/devel/kesh-101-1/_bmad-output/implementation-artifacts/101-1-pain001-schema-six.md`. Diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-1/diff-p6-ciblee.patch`. Rapport précédent : `validation-P5.md` du même dossier.

Décisions de Guy du 2026-12-10 (ne se rediscutent pas) : refus du compte non suisse ou du QR-IBAN **à la création du lot seulement** ; règle 3 du manuel avec la phrase « Si votre banque refuse le fichier, un administrateur annule le lot depuis sa fiche en attestant que les paiements ont été rejetés ».

Une seule lentille : **chaque phrase changée est-elle vraie au code et sans défaut neuf ?** Règle 3 (« avant la mise à jour », exception des lots sans fichier gardé : `download_pain001`, état « téléchargement inconnu ») ; « IBAN suisse ou liechtensteinois » contre le code de validation ; variantes de `PaymentError` (`EmptyBatch`, `TooLong`, `Xml`) au code et leur traitement prescrit ; `docs/api-external.md` l. 311 ; note de version sans LaTeX.
Tout finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-1/validation-P6-ciblee.md` — findings C/H/M/L avec preuve, puis **axes exercés et non exercés**.
