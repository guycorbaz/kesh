# Story 85-6b : Mention d'autoliquidation — code dédié et case par facture

Status: split

Découpée le 2026-12-16 en **85-6b1** et **85-6b2** (règle de splitting préventif : la story touchait plus de cinq
modules).

- [85-6b1 — serveur, migration et rendu](85-6b1-autoliquidation-serveur.md) : attribut du code, code `PSETRUE`, case de la
  facture, proposition, gel à la validation, avoir, avertissements, API, exports, sauvegarde, PDF, manuel et
  `docs/api-external.md` côté serveur, vecteurs communs. Migration : oui.
- [85-6b2 — l'écran](85-6b2-autoliquidation-ecran.md) : case du formulaire, fiche, dialogue des codes, miroir TS,
  avertissements à l'écran, captures, E2E, manuel de l'écran. Migration : non. Dépend de 85-6b1.

Le texte intégral de la fiche d'origine (contexte, 21 AC, tâches, choix C-6b-* et questions Q-6b-*) reste dans
l'historique git ; il est repris, réparti, dans les deux fiches ci-dessus.
