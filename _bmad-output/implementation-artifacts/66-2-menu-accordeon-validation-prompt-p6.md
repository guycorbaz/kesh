# Validation P6 de la fiche 66-2 (menu latéral en accordéon, #852, #959) — prompt

Tu fais la **passe P6 de validation** de la fiche `_bmad-output/implementation-artifacts/66-2-menu-accordeon.md`, dans le
worktree `/home/gcorbaz/devel/kesh-66-2` (workflow `bmad-create-story`, mode *validate*). Contexte frais. Lis `CLAUDE.md`,
`docs/agents-orchestration.md` § 6, les issues #852, #959 et #247 (`gh issue view N --comments`).

La P1 (Opus, 0/0/8/9, `22f426f8b`) puis la P2 (Sonnet, 0/0/3/6, `bf2ef71ad`, rapport `/home/gcorbaz/devel/kesh-gate-logs/e66/66-2/66-2-validation-p2.md`) puis la P3 (Opus, 0/0/4/5, `b97f215b4`, signal de recyclage sur l'`ontoggle`, story non découpée par le Project Lead) puis la P4 (Sonnet, 0/0/1/8, `3c7391e3f`) ont été remédiées (liste au Change Log de la fiche). Vérifie que la remédiation
tient et cherche ce qu'elle n'a pas vu. Les questions au Project Lead sont tranchées (section « Décisions du Project Lead ») ;
vérifie que la fiche les suit. Juge en particulier si la séparation `choice` / `touched` et la réconciliation tiennent sans défaut nouveau.

## Interdits

Lecture seule : tu n'écris **que** ton rapport. Aucune modification de fichier du dépôt, aucun commit, aucun push, aucune
commande `gh` qui écrit, aucun script mutant, aucun build, test, `npm`, `cargo`, `docker`.

## Axes (tous à exercer, et à déclarer exercés ou non)

1. Prémisses au code (`frontend/src/routes/(app)/+layout.svelte`, `navGroups`, stockage du choix) : sites cités par `grep -nF`.
2. Comportement : un seul groupe ouvert, défaut, refermeture, auto-dépliage sans écriture, oubli au changement de chemin,
   lecture de l'ancien format mémorisé, `ontoggle` de réconciliation, accessibilité (AC6).
3. AC et tests : chacun vérifiable, chaque mutation M1 à M7 tuée par un test nommé ; inventaire des sites non résolus
   (E2E existants qui supposent deux groupes ouverts : grep sur `nav-group-`).
4. Manuel : `docs/manual/` contre la fiche et le code, **PDF compris**, aplati avant de greper
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; fichier partagé avec la 66-1.
5. Recette visuelle, gates, statut de la fiche (elle porte `ready-for-dev` alors que la validation n'est pas finie), décomptes.

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/e66/66-2/66-2-validation-p6.md` : findings numérotés avec sévérité et preuve ; décompte ;
axes exercés et non exercés. Réponds par le décompte et les findings au-dessus de LOW, en une ligne chacun.

## Contexte de la P6

P5 (Opus, 0/0/3/9) remédiée hors F2 (`9330fa6b7`), puis **décision du Project Lead du 2026-11-28 : les `<details>` sont remplacés par des boutons** (`df7d5ff84`) — la réconciliation de l'`ontoggle`, AC3 bis et M8 disparaissent. Passe complète en contexte frais sur cette nouvelle conception : bouton `aria-expanded`/`aria-controls`, liste `hidden` enveloppant le `<ul>`, clavier (Entrée, Espace, ordre de tabulation), liens d'un groupe fermé non atteignables, axe-core, inventaire des sélecteurs `details`/`summary`/`nav-group-*` de toutes les specs, M12. Vérifie qu'aucune trace active de la réconciliation ne reste et cherche ce que les passes n'ont pas vu. Plafond de huit passes : c'est la sixième.
