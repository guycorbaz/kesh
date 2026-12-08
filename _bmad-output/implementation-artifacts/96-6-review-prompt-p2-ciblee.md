# Story 96-6 — revue de code, passe ciblée P2 (Sonnet)

Contexte frais, une seule lentille : **le lot de corrections de la revue P1** (le commit qui a ajouté ce fichier). Aucun code de production n'y change.

1. `settings-page.test.ts`, « valeur relue égale à la saisie à l'écriture près » : la saisie diffère-t-elle vraiment de la valeur relue, et le test échoue-t-il si `IDE_NORMALIZERS` disparaît du seul `reloadAfterConflict` ?
2. Manuel, `docs/manual/fr/chapitres/utilisateur/facturation.tex`, R099 et R122 : un rappel est-il refusé quand l'en-tête ne tient pas sur la page (`invoice_email.rs`, `invoice_pdf_service.rs`) ? Une autre phrase du manuel (`.tex`, puis PDF aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) dit-elle encore « facture ou avoir » pour ce refus ? Un PDF en retard sur le `.tex` n'est pas un finding : il se régénère à la release.
3. Fiche : Change Log lisible et dans l'ordre, File List égale à `git diff --name-only 2c09ce5b0..941073347`.
4. Aucun chemin de la station, aucun mot-clé de fermeture dans le commit.

N'écrire aucun fichier ; ni cargo, ni npm, ni make, ni docker, ni script qui écrit. Citer la ligne lue ; prouver une absence par `grep -nF`. Rendre le décompte C/H/M/L et la liste des axes exercés et non exercés, même à 0 finding.
