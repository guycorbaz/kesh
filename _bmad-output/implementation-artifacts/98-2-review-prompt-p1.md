# Prompt de la revue de code P1 — story 98-2 (couleurs, filets et contrastes)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. Le développement (Opus 5.5) a livré sur la branche
`story/98-2-couleurs-filets-et-contrastes`, partie de la 98-1. Frontend, manuel et charte seulement : ni migration, ni API,
ni libellé neuf.

## Mission

Relis, comme un relecteur adversarial, ce que la story ajoute à la 98-1 :

```sh
git diff 0b4605460...HEAD -- frontend docs/manual _bmad-output/planning-artifacts/ux-design-specification.md
```

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Recette
visuelle*), `docs/agents-orchestration.md` § 6, la fiche
`_bmad-output/implementation-artifacts/98-2-couleurs-filets-et-contrastes.md` (décisions C-1 à C-11, AC1 à AC12, angles
morts, Dev Agent Record), le fichier d'epic `_bmad-output/planning-artifacts/epic-98-socle-interface.md`, et
`docs/manual/guide-de-redaction.md`.

## Captures jointes (à ouvrir, avant et après au même cadrage)

Dossier `kesh-gate-logs/s98-2/`, voisin du dépôt : `avant/` et `apres/`, chaque vue en `-1440.png` et `-1280.png`, et la page
`avant-apres.html` qui les met côte à côte. Ouvre au moins, des deux côtés : `factures`, `factures-fournisseurs-survol`,
`echeancier`, `champs-focus-desactive`, `champ-en-erreur`, `lot-de-paiement`, `rapport-bilan`, `rapport-balance`,
`import-bancaire-avis`, `infobulle-comptable`, `ecriture-dialogue`, `ecriture-saisie-assistant`,
`facture-fournisseur-saisie-qr`, `contacts-systeme-sombre`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC.** Pour chacun des AC1 à AC12, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait est
   un finding.
2. **La cascade d'`app.css`.** Couches et spécificités des cinq règles (filets, champs, liens, contours colorés,
   `border-border` d'un champ) contre les classes du source. Cherche l'élément que l'une d'elles change à tort : un bouton
   bleu ou rouge sans bordure voulue, un champ en erreur qui porterait deux classes, un lien souligné dont la couleur doit
   rester, un lien sur un fond foncé, une case à cocher, un champ de fichier, un composant tiers (Sonner, bits-ui).
3. **Les couleurs.** Les valeurs d'`app.css` contre C-2, C-3, C-4 et C-6 ; les contrastes recalculés ; ce que lit chaque
   classe (`--text-color-*` avant `--color-*`). Cherche un texte d'état posé sur un fond que la garde ne nomme pas, et tout
   emploi direct de `var(--color-…)` dans un `<style>` ou un script qui garderait l'ancienne couleur pour un texte.
4. **Les gardes.** `theme-contrastes.test.ts`, `jetons-non-definis.test.ts` (table vide, noms d'attribut),
   `link-class.test.ts`, `pastilles-inventory.test.ts` : que laissent-elles passer qu'elles disent attraper ? Leurs sondes
   prouvent-elles quelque chose ? Une classe neuve sans définition peut-elle échapper à la règle du nom d'attribut ?
5. **Rien d'autre ne change (AC9).** Aucun fichier d'écran de la TVA dans le diff ; graphiques de l'accueil ; boutons pleins ;
   bordures d'avis ; `data-testid`. L'inventaire des treize boutons et liens à contour coloré (C-5) est-il encore complet ?
6. **Pastille de paiement (AC6).** Table des tons contre `paymentStatusOf` ; libellés inchangés dans les quatre langues ;
   l'`aria-label` retiré ne manquait-il à personne ?
7. **Accessibilité.** Focus visible sur un champ, un bouton, un lien et une icône ; élément désigné d'un menu et d'une liste ;
   infobulle comptable ; AC8 (système en sombre).
8. **L'allure, sur les captures.** Les totaux des rapports se détachent-ils ? « En retard » se voit-il sur sa ligne ? Un champ
   désactivé se distingue-t-il ? Un écran paraît-il cassé, ou deux gris voisins jurent-ils ?
9. **Le manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § `sec:echeancier`, règles R461) contre le code,
   règle par règle, dont la facture réglée en partie après son échéance. Toute règle visible y figure-t-elle ? Cherche dans
   les deux manuels français les phrases qui nomment une couleur (« en rouge », « bordé d'orange », « souligné »,
   « grisé ») et dis si chacune reste vraie. **PDF compris**, aplatis :
   `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. Les PDF versionnés ne portent pas encore le texte neuf, et c'est voulu :
   ils se régénèrent à la release. Vérifie qu'aucun PDF n'est dans le diff.
10. **La charte** (`ux-design-specification.md`, § *Système de Couleurs*) contre `app.css`, valeur par valeur, ratios
    recalculés.
11. **Propagation.** `grep` de `indigo`, `#645`, `non défini`, `#64748b`, `#fef3c7`, `PaymentStatusBadge` dans le code, les
    tests, les manuels et le site : un commentaire ou une phrase devenus faux ?
12. **Chiffres du Dev Agent Record.** Recompte ceux qui se recomptent depuis la source, avec leur périmètre.

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, `push` ; pas de `sed -i`, de redirection
  (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `docker`, `make` ; pas de
  `scripts/prepare-release.sh` ni d'autre script mutant.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le
correctif proposé ; puis la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas
comme passe. Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté. Un cas
rare qui ne fausse ni les comptes ni les données s'écrit, il ne se code pas.
