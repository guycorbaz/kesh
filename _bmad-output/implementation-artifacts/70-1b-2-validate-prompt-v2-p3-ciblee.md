# 70-1b-2 — validation v2-P3, passe ciblée (Haiku, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni script mutant, ni `cargo`/`npm`, rien sur GitHub.

Objet : **le seul commit `1a9e168fc`** (lot des LOW de la v2-P2) de la fiche `/home/gcorbaz/devel/kesh-70-1b-2/_bmad-output/implementation-artifacts/70-1b-2-facture-prix-dates.md` (et des retouches de `70-1b-3-bouton-prix-catalogue.md`, `sprint-status.yaml`). Diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-2/diff-v2-p3-ciblee.patch`. Rapport précédent : `validation-v2-P2.md` du même dossier.

Une seule lentille : **chaque phrase changée est-elle vraie au code et sans défaut neuf ?** Lignes citées (`invoice_pdf_service.rs` `lignes_pdf`, bras `Reminder`, signature ; `ProductPicker.svelte` ; `InvoiceForm.test.ts`), sélecteurs proposés (`div.font-medium`, `data-testid`), format « 1’000.00 » de la fiche validée contre le code d'affichage, contrôle T6 réalisable, mutations d'AC-3, YAML.
Tout finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-2/validation-v2-P3-ciblee.md` — findings C/H/M/L avec preuve, puis **axes exercés et non exercés**.
