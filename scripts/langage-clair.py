#!/usr/bin/env python3
"""Mesure de langage clair d'un chapitre des manuels LaTeX de Kesh (version de base).

Outil de la story 77-1a (Epic 77, #1507), employé pour chiffrer un chapitre avant et
après sa réécriture. Il ne rend aucun verdict en CI : la version complète et testée,
avec sa liste fermée de chapitres, est celle de la story 77-1c. Les règles qu'il
applique sont décrites dans `docs/manual/guide-de-redaction.md`.

Lancement (bibliothèque standard seule), sur le **fichier de chapitre** (story 77-0 : un
chapitre vit dans `docs/manual/fr/chapitres/<manuel>/<nom>.tex`) :

    python3 -I scripts/langage-clair.py mesure    docs/manual/fr/chapitres/utilisateur/facturation.tex --label sec:facturation
    python3 -I scripts/langage-clair.py mesure    docs/manual/fr/chapitres/utilisateur/facturation.tex --lignes A-B
    python3 -I scripts/langage-clair.py glossaire docs/manual/fr/chapitres/utilisateur/facturation.tex --label sec:facturation
    python3 -I scripts/langage-clair.py structure docs/manual/fr/chapitres/utilisateur/facturation.tex --label sec:facturation

Sans `--label`, le chapitre est celui du premier `\\section` du fichier, étiqueté ou non.
`--lignes A-B` compte dans le fichier de chapitre. Un fichier maître (`user-manual.tex`,
`admin-manual.tex`) ne porte plus de texte : le script le refuse (code 2) en nommant le
dossier des chapitres.

Commandes :

- `mesure` : phrases (nombre, moyenne, médiane, maximum), phrases au-dessus du seuil
  (25 mots en description, 20 dans une étape `keshetapes`), paragraphes de plus de
  cinq phrases. `--detail` liste chaque dépassement avec sa ligne.
- `glossaire` : les termes à éviter du glossaire (`\\keshterme{terme}{définition}{à éviter}`,
  annexe `sec:glossaire-comptable`) trouvés dans le chapitre. Le glossaire se lit dans
  l'annexe du manuel utilisateur, `--glossaire`, par défaut
  `<dossier parent du dossier du fichier mesuré>/utilisateur/annexes.tex`.
- `structure` : chaque `\\subsection` porte `\\keshconcept`, `\\keshmiseenoeuvre` et
  `\\keshregles`, dans cet ordre, une fois chacun ; ni `\\subsubsection` ni `\\paragraph` ;
  aucune `\\keshscreenshot` hors de la partie « mise en œuvre ». Compte aussi les
  marqueurs de règle `% R###`.

Ce qui compte pour un mot : un code (`\\texttt`, `\\keshcommand`…), une formule, un renvoi
(`\\S\\ref`), une citation entre guillemets « … » (citation de l'écran). Ce qui est exclu :
commentaires, listings, noms de fichier de capture, URL, titres de section.
Angles morts connus (relus à la main) : une citation longue compte pour un mot ; les
abréviations hors de la liste fermée coupent une phrase.

Code de sortie : 0 si aucun écart, 1 sinon, 2 sur une erreur d'emploi.
"""

from __future__ import annotations

import argparse
import os
import re
import statistics
import sys
from dataclasses import dataclass

SEUIL_DESCRIPTION = 25
SEUIL_ETAPE = 20
SEUIL_PARAGRAPHE = 5

# Abréviations qui ne terminent pas une phrase (liste fermée).
# « etc. » n'y est pas : il finit le plus souvent une phrase.
ABREVIATIONS = ["p. ex.", "p.~ex.", "cf.", "ex.", "art.", "Art.", "al.", "ch.", "env."]

# Commandes dont l'argument compte pour un seul mot.
CMD_UN_MOT = {"texttt", "keshcommand", "keshpath", "keshkey", "url", "verb"}
# Commandes supprimées avec leur argument.
CMD_SUPPRIMEES = {"label", "index", "keshscreenshot", "vspace", "hspace", "includegraphics"}
# Environnements exclus de la mesure.
ENV_EXCLUS = {"lstlisting", "verbatim", "tikzpicture", "figure"}
ENV_LISTES = {"itemize", "enumerate", "description", "keshetapes"}
TITRES = ("\\section", "\\subsection", "\\subsubsection", "\\paragraph", "\\keshconcept",
          "\\keshmiseenoeuvre", "\\keshregles")


@dataclass
class Unite:
    """Un paragraphe ou un item, avec sa ligne de départ et son contexte."""

    ligne: int
    texte: str
    etape: bool = False


@dataclass
class Phrase:
    ligne: int
    mots: int
    texte: str
    etape: bool


def lire_lignes(chemin: str) -> list[str]:
    with open(chemin, encoding="utf-8") as f:
        return f.read().split("\n")


def bornes_depuis(lignes: list[str], debut: int) -> tuple[int, int]:
    """Bornes (indices 0, fin exclue) du chapitre ouvert par la ligne `debut`, un \\section
    ou un \\subsection."""
    niveau = "\\section" if lignes[debut].lstrip().startswith("\\section") else "\\subsection"
    fin = len(lignes)
    for j in range(debut + 1, len(lignes)):
        l = lignes[j].lstrip()
        if l.startswith("\\section") or (niveau == "\\subsection" and l.startswith("\\subsection")):
            fin = j
            break
    # Le filet de commentaire qui précède le \section suivant reste hors du chapitre.
    while fin - 1 > debut and lignes[fin - 1].lstrip().startswith("%"):
        fin -= 1
    return debut, fin


def bornes_label(lignes: list[str], label: str) -> tuple[int, int]:
    """Bornes (indices 0, fin exclue) du \\section qui porte \\label{label}."""
    cle = "\\label{" + label + "}"
    debut = next((i for i, l in enumerate(lignes) if cle in l), None)
    if debut is None:
        raise SystemExit(f"étiquette introuvable : {label}")
    # Le \section qui porte l'étiquette est sur la même ligne ou juste au-dessus.
    while debut > 0 and not lignes[debut].lstrip().startswith(("\\section", "\\subsection")):
        debut -= 1
    return bornes_depuis(lignes, debut)


def bornes_premier_section(lignes: list[str], fichier: str) -> tuple[int, int]:
    """Bornes du chapitre porté par le premier \\section du fichier, étiqueté ou non."""
    debut = next((i for i, l in enumerate(lignes) if l.lstrip().startswith("\\section")), None)
    if debut is None:
        print(f"aucun \\section dans {fichier} ; donnez --label ou --lignes", file=sys.stderr)
        raise SystemExit(2)
    return bornes_depuis(lignes, debut)


def refuser_maitre(chemin: str, lignes: list[str]) -> None:
    """Un fichier maître coupé en chapitres ne porte pas de texte : code 2, avec le dossier
    des chapitres, au lieu de ne rien mesurer."""
    if any(re.match(r"\\input\{chapitres/", l) for l in lignes):
        dossier = os.path.join(os.path.dirname(chemin) or ".", "chapitres")
        print(f"{chemin} est un fichier maître : le texte vit dans les fichiers de chapitre "
              f"de {dossier}/<manuel>/ ; mesurer le fichier du chapitre", file=sys.stderr)
        raise SystemExit(2)


def extraire(args: argparse.Namespace) -> tuple[list[str], int]:
    lignes = lire_lignes(args.fichier)
    refuser_maitre(args.fichier, lignes)
    if args.lignes:
        a, b = (int(x) for x in args.lignes.split("-"))
        return lignes[a - 1:b], a
    if args.label is None:
        d, f = bornes_premier_section(lignes, args.fichier)
    else:
        d, f = bornes_label(lignes, args.label)
    return lignes[d:f], d + 1


def sans_commentaire(ligne: str) -> str:
    return re.sub(r"(?<!\\)%.*$", "", ligne)


def argument(texte: str, i: int) -> tuple[str, int]:
    """Lit l'argument entre accolades qui commence en `i` (accolades imbriquées)."""
    if i >= len(texte) or texte[i] != "{":
        return "", i
    prof = 0
    for j in range(i, len(texte)):
        if texte[j] == "\\":
            continue
        if texte[j] == "{" and (j == 0 or texte[j - 1] != "\\"):
            prof += 1
        elif texte[j] == "}" and texte[j - 1] != "\\":
            prof -= 1
            if prof == 0:
                return texte[i + 1:j], j + 1
    return texte[i + 1:], len(texte)


def remplacer_cmd(texte: str, noms: set[str], par: str | None) -> str:
    """Remplace \\nom{…} (arguments successifs compris) par `par`, ou par rien."""
    motif = re.compile(r"\\(" + "|".join(sorted(noms)) + r")\b\*?")
    sortie, i = [], 0
    while True:
        m = motif.search(texte, i)
        if not m:
            sortie.append(texte[i:])
            return "".join(sortie)
        sortie.append(texte[i:m.start()])
        j = m.end()
        while j < len(texte) and texte[j] == "[":
            k = texte.find("]", j)
            j = len(texte) if k < 0 else k + 1
        while j < len(texte) and texte[j] == "{":
            _, j = argument(texte, j)
        if par:
            sortie.append(" " + par + " ")
        i = j


def citations(texte: str) -> str:
    """Une citation « … » (guillemets imbriqués compris) compte pour un mot."""
    sortie, prof = [], 0
    for c in texte:
        if c == "«":
            if prof == 0:
                sortie.append(" CITATION ")
            prof += 1
        elif c == "»" and prof > 0:
            prof -= 1
        elif prof == 0:
            sortie.append(c)
    return "".join(sortie)


def nettoyer(texte: str) -> str:
    t = texte
    t = re.sub(r"\\href\{[^}]*\}", "", t)
    t = remplacer_cmd(t, CMD_SUPPRIMEES, None)
    t = remplacer_cmd(t, CMD_UN_MOT, "CODE")
    t = re.sub(r"\$[^$]*\$", " FORMULE ", t)
    t = re.sub(r"\\S\s*\\ref\{[^}]*\}", " §REF ", t)
    t = re.sub(r"\\(page)?ref\{[^}]*\}", " REF ", t)
    t = re.sub(r"\\S\b", " § ", t)
    t = t.replace("\\&", " et ").replace("\\%", "%").replace("\\_", "_").replace("\\#", "#")
    t = t.replace("\\ldots", "…").replace("\\\\", " ")
    t = citations(t)
    for ab in ABREVIATIONS:
        t = t.replace(ab, ab.replace(".", "").replace("~", " "))
    t = re.sub(r"\\[a-zA-Z@]+\*?(\[[^\]]*\])?", " ", t)  # commandes restantes, argument gardé
    t = t.replace("{", " ").replace("}", " ").replace("~", " ")
    t = re.sub(r"-{2,3}", " ", t)
    return re.sub(r"\s+", " ", t).strip()


def unites(lignes: list[str], premiere: int) -> list[Unite]:
    """Découpe le chapitre en paragraphes et en items."""
    res: list[Unite] = []
    courant: list[str] = []
    debut = premiere
    exclu = 0
    pile: list[str] = []

    def clore():
        nonlocal courant
        txt = " ".join(courant).strip()
        if txt:
            res.append(Unite(debut, txt, etape=bool(pile) and pile[-1] == "keshetapes"))
        courant = []

    for n, brute in enumerate(lignes, start=premiere):
        ligne = sans_commentaire(brute)
        # Coupe avant \begin, \end et \item, pour les traiter en début de ligne.
        morceaux = re.split(r"(?=\\begin\{|\\end\{|\\item\b)", ligne)
        for m in morceaux:
            s = m.strip()
            env = re.match(r"\\(begin|end)\{([^}]*)\}", s)
            if env:
                genre, nom = env.groups()
                if nom in ENV_EXCLUS:
                    exclu += 1 if genre == "begin" else -1
                    clore()
                    continue
                clore()
                if nom in ENV_LISTES:
                    if genre == "begin":
                        pile.append(nom)
                    elif pile:
                        pile.pop()
                reste = s[env.end():]
                reste = re.sub(r"^\[[^\]]*\]", "", reste)  # titre d'encadré
                # Arguments d'environnement (largeur et colonnes d'un tableau) : exclus.
                while genre == "begin" and reste.lstrip().startswith("{"):
                    _, k = argument(reste.lstrip(), 0)
                    reste = reste.lstrip()[k:]
                if reste.strip():
                    debut = n
                    courant.append(reste)
                continue
            if exclu:
                continue
            if s.startswith("\\keshscreenshot"):
                clore()
                i = s.index("{")
                _, i = argument(s, i)
                legende, _ = argument(s, i)
                res.append(Unite(n, legende))
                continue
            if s.startswith(TITRES):
                clore()
                # Le titre est exclu ; un texte qui le suit sur la ligne (\paragraph en
                # continu) est mesuré.
                k = s.find("{")
                reste = argument(s, k)[1] if k >= 0 else len(s)
                reste = re.sub(r"^(\s*\\label\{[^}]*\})+", "", s[reste:])
                if reste.strip():
                    debut = n
                    courant.append(reste)
                continue
            if s.startswith("\\item"):
                clore()
                debut = n
                courant.append(re.sub(r"^\\item(\[[^\]]*\])?", "", s))
                continue
            if not s:
                if m is morceaux[-1] and not ligne.strip():
                    clore()
                continue
            if not courant:
                debut = n
            courant.append(s)
    clore()
    return res


def phrases(u: Unite) -> list[Phrase]:
    # Une cellule de tableau (séparée par & ou \\) se mesure comme une phrase.
    cellules = re.split(r"(?<!\\)&|\\\\", u.texte)
    res = []
    for cellule in cellules:
        res.extend(_phrases_de(nettoyer(cellule), u))
    return res


def _phrases_de(texte: str, u: Unite) -> list[Phrase]:
    res = []
    for bout in re.split(r"(?<=[.!?…])\s+(?=[A-ZÀ-ÖØ-Þ«(0-9\\§])", texte):
        mots = [w for w in bout.split() if re.search(r"\w", w)]
        if mots:
            res.append(Phrase(u.ligne, len(mots), bout, u.etape))
    return res


def cmd_mesure(args: argparse.Namespace) -> int:
    lignes, premiere = extraire(args)
    us = unites(lignes, premiere)
    toutes = [p for u in us for p in phrases(u)]
    if not toutes:
        print("aucune phrase")
        return 1
    longues = [p for p in toutes if p.mots > (SEUIL_ETAPE if p.etape else SEUIL_DESCRIPTION)]
    # Un tableau n'est pas un paragraphe : ses cellules se mesurent, non leur nombre.
    paragraphes = [(u, len(phrases(u))) for u in us
                   if len(phrases(u)) > SEUIL_PARAGRAPHE and not re.search(r"(?<!\\)&", u.texte)]
    compte = [p.mots for p in toutes]
    plus_longue = max(toutes, key=lambda p: p.mots)
    print(f"lignes mesurées         : {premiere} à {premiere + len(lignes) - 1}")
    print(f"phrases                 : {len(toutes)}")
    print(f"mots par phrase, moyenne : {statistics.mean(compte):.1f}")
    print(f"mots par phrase, médiane : {statistics.median(compte):g}")
    print(f"plus longue             : {plus_longue.mots} mots (ligne {plus_longue.ligne})")
    print(f"au-dessus du seuil      : {len(longues)} (25 mots, 20 dans une étape)")
    print(f"au-dessus de 25 mots    : {sum(1 for p in toutes if p.mots > SEUIL_DESCRIPTION)}")
    print(f"paragraphes > 5 phrases : {len(paragraphes)}")
    if args.detail:
        for p in longues:
            print(f"  ligne {p.ligne} ({p.mots} mots{', étape' if p.etape else ''}) : {p.texte[:160]}")
        for u, n in paragraphes:
            print(f"  paragraphe ligne {u.ligne} : {n} phrases")
    return 1 if longues or paragraphes else 0


def entrees_glossaire(lignes: list[str]) -> list[tuple[str, list[str]]]:
    d, f = bornes_label(lignes, "sec:glossaire-comptable")
    texte = "\n".join(sans_commentaire(l) for l in lignes[d:f])
    res = []
    for m in re.finditer(r"\\keshterme(?=\{)", texte):
        terme, i = argument(texte, m.end())
        _, i = argument(texte, i)
        eviter, _ = argument(texte, i)
        res.append((terme, [e.strip() for e in eviter.split(";") if e.strip()]))
    return res


def chemin_glossaire(args: argparse.Namespace) -> str:
    """`--glossaire`, ou l'annexe du manuel utilisateur voisine du chapitre mesuré :
    `<dossier parent du dossier du fichier>/utilisateur/annexes.tex` (le glossaire n'est
    jamais dans l'annexe de l'administration)."""
    if args.glossaire:
        return args.glossaire
    parent = os.path.dirname(os.path.dirname(os.path.abspath(args.fichier)))
    return os.path.join(parent, "utilisateur", "annexes.tex")


def cmd_glossaire(args: argparse.Namespace) -> int:
    lignes_fichier = lire_lignes(args.fichier)
    refuser_maitre(args.fichier, lignes_fichier)
    toutes = lire_lignes(chemin_glossaire(args))
    entrees = entrees_glossaire(toutes)
    lignes, premiere = extraire(args)
    trouves = 0
    for terme, eviter in entrees:
        for e in eviter:
            motif = re.compile(r"(?<!\w)" + re.escape(e).replace(r"\ ", r"[\s~]+") + r"(?!\w)", re.I)
            for n, l in enumerate(lignes, start=premiere):
                if motif.search(sans_commentaire(l)):
                    trouves += 1
                    print(f"ligne {n} : « {e} » (écrire « {terme} »)")
    print(f"entrées du glossaire : {len(entrees)} ; termes à éviter trouvés : {trouves}")
    return 1 if trouves else 0


def cmd_structure(args: argparse.Namespace) -> int:
    lignes, premiere = extraire(args)
    erreurs: list[str] = []
    attendu = ["\\keshconcept", "\\keshmiseenoeuvre", "\\keshregles"]
    section: tuple[int, str] | None = None
    vues: list[str] = []
    partie = None
    sections = 0

    def clore():
        if section and vues != attendu:
            erreurs.append(f"ligne {section[0]} : « {section[1]} » porte {vues or 'aucune partie'}")

    for n, brute in enumerate(lignes, start=premiere):
        l = sans_commentaire(brute)
        m = re.search(r"\\subsection\*?\{([^}]*)\}", l)
        if m:
            clore()
            sections += 1
            section, vues, partie = (n, m.group(1)), [], None
        for p in attendu:
            if re.search(re.escape(p) + r"(?![a-zA-Z])", l):
                vues.append(p)
                partie = p
        if re.search(r"\\subsubsection\b", l):
            erreurs.append(f"ligne {n} : \\subsubsection")
        if re.search(r"\\paragraph\{", l):
            erreurs.append(f"ligne {n} : \\paragraph")
        if "\\keshscreenshot" in l and partie != "\\keshmiseenoeuvre":
            erreurs.append(f"ligne {n} : capture hors de la partie « mise en œuvre »")
    clore()
    # Tous les marqueurs d'un commentaire (`% R910 R1009`), non le seul premier.
    regles = sorted({m for l in lignes if "% R" in l
                     for m in re.findall(r"R\d{3,}[a-z]?", l[l.index("% R"):])})
    for e in erreurs:
        print(e)
    print(f"sous-sections : {sections} ; erreurs de structure : {len(erreurs)} ; "
          f"marqueurs de règle distincts : {len(regles)}")
    return 1 if erreurs else 0


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("commande", choices=["mesure", "glossaire", "structure"])
    p.add_argument("fichier")
    g = p.add_mutually_exclusive_group()
    g.add_argument("--label", default=None, help="étiquette du chapitre (défaut : le premier \\section du fichier)")
    g.add_argument("--lignes", help="bornes A-B (incluses), au lieu du chapitre entier")
    p.add_argument("--detail", action="store_true", help="liste chaque dépassement")
    p.add_argument("--glossaire", help="fichier qui porte sec:glossaire-comptable (défaut : "
                   "<dossier parent>/utilisateur/annexes.tex)")
    args = p.parse_args()
    return {"mesure": cmd_mesure, "glossaire": cmd_glossaire, "structure": cmd_structure}[args.commande](args)


if __name__ == "__main__":
    sys.exit(main())
