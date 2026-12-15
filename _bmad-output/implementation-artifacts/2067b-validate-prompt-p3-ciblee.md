# 2067b — validation de la fiche, P3 ciblée (Haiku, contexte frais, une lentille)

Lentille unique : **la remédiation `b9ea4a6f9` de la P2 a-t-elle fermé ses constats sans en créer ?** Tu lis la fiche `_bmad-output/implementation-artifacts/2067b-rester-connecte-case.md` (worktree `/home/gcorbaz/devel/kesh-2067`, branche `story/2067-rester-connecte`), le diff aplati de cette seule remédiation `/home/gcorbaz/devel/kesh-gate-logs/s2067/diff-2067b-P2-remediation.diff`, et le rapport `/home/gcorbaz/devel/kesh-gate-logs/s2067/validation-2067b-P2.md` (M1-M3, L1-L9).

Pour chaque constat de la P2 : fermé / en partie / non, avec la ligne de la fiche citée. Puis cherche ce que la remédiation a introduit : test ou mutation qui ne rougirait pas (en particulier M5, M5b, M7-M9 et les tests T-FE-2, T-FE-3, T-FE-5 contre le code réel : `frontend/src/lib/shared/utils/api-client.ts` (`doRefresh`), `frontend/src/lib/app/stores/auth.svelte.ts` (`hydrate`, `BroadcastChannel`), lus au code), référence d'issue fausse (la 2067b porte `refs #2073`, jamais une résolution de #2067), marqueurs R1280-R1284 cohérents, contradiction avec la 2067a (`2067a-rester-connecte-serveur.md`, à lire pour les seuls points de contact : drapeau de `/health`, `rememberDevice` de `/me`). Un premier lot de cette remédiation a été appliqué par un script Python : vérifie qu'il n'a rien abîmé (encodage, tableaux Markdown, lignes dupliquées ou tronquées dans les sections en-tête, S22, S23, S30).

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié ; sinon, le constat ne compte pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/s2067/validation-2067b-P3.md`. Réponse finale : bilan en huit lignes.
