//! Gardes de texte — Story 15-14a (C-15-14-8) : la documentation et les replis
//! disent ce que Kesh fait réellement.
//!
//! Ces tests ne démarrent ni serveur ni base : ils lisent des fichiers du dépôt
//! (`env!("CARGO_MANIFEST_DIR")` + `../../`). ⚠️ **Chaque assertion négative est
//! adossée à une assertion positive sur le même fichier** — le fichier a bien été
//! lu et contient la section attendue —, sans quoi un chemin faux ou une lecture à
//! vide rendrait un vert muet.
//!
//! | Garde | Issue | Objet |
//! |---|---|---|
//! | G2 | #547 | aucun renvoi au menu « Réglages » (le menu s'appelle « Paramètres ») |
//! | G4 | #488, #291 | trois plans comptables réels, ni Sterchi, ni KMU, ni import fictif |
//! | G4-bis | #488 | tout numéro de compte cité en exemple (manuel, guide, catalogues) existe dans un plan livré, sous son nom |
//! | G4-ter | #488 | la forme « NNNN Nom » de compte est juste partout ailleurs (manuels, README, code) |
//! | G5 | #458 | aucun « dossier surveillé » : l'import de factures se lance à la main |
//! | G6 | #449 | la faille KF-036 n'est plus annoncée ouverte : corrigée depuis la v0.10.0 |
//! | G7 | #432 | toute référence d'issue du README est un lien vers la même issue |
//! | G9 | #569, #547 | les replis Rust égalent la valeur fr-CH de leur clé |
//! | G12 | #569 | le manuel et le guide d'API disent l'ordre de réouverture |
//! | G18 | #127 | une installation porte une société (Story 15-14b) |
//! | G18-ter | #127 | aucun texte d'écran ne promet « toutes les sociétés » (sauvegarde d'installation comprise) hors une liste fermée assumée |
//! | G18-bis | #127 | le manuel utilisateur dit comment on entre : compte créé par l'administrateur, connexion par identifiant |
//! | G19 | release 0.13.0 | toute URL `raw.githubusercontent.com` du dépôt (manuels, README, site) pointe sur le tag `v<\keshVersion>`, jamais sur `main` |
//! | G20 | #616, #617, #619 | ni case « Compte de banque » au plan comptable, ni CAMT.053 présenté comme universel ; l'écran d'import dit « CAMT.053 ou CSV » dans les quatre langues |
//! | G21 | #697 | le `FROM rust:` du `Dockerfile` et le `channel` de `rust-toolchain.toml` désignent la même chaîne (même mineure, même patch si les deux en portent un) ; le `ARG REGISTRY` du `Dockerfile` vaut `docker.io/library` par défaut, avant le premier `FROM`, et `release.yml` ne le remplace pas |
//! | G22 | #503 | la sauvegarde automatique : le manuel dit la reprise au bout d'une heure et le bandeau à partir d'au moins deux intervalles ; le rappel de l'écran dit le volume (nombre conservé plus une, une par import jamais purgée) dans les quatre langues |
//! | G23 | #723 | le serveur MCP : le manuel liste exactement les plages admises par défaut et les cinq portées (dans l'ordre), nomme `100.64.0.0/10` hors des défauts ; l'écran le nomme, ainsi que Traefik et Docker, dans les quatre langues |
//! | G24 | #816 | la table des libellés de `reason` de l'écran de saisie d'un relevé (`manual-statement-reason-label.ts`) a exactement les clés de `ManualStatementReason::ALL`, dans les deux sens |
//! | G25 | #1161 | l'axe analytique s'appelle « compte analytique » : ni « projet » ni sa traduction dans la valeur des quatre catalogues, les manuels français, `api-external.md`, le README et les littéraux de `routes/projects.rs` et `kesh-report/src/pdf.rs` (hors liste fermée d'exceptions au sens courant) |
//! | G26 | #1802 | aucun nom de logiciel ou d'entreprise tiers dans un fichier public (contenu et chemin), contrôlé par des empreintes qui ne nomment personne |
//! | G27 | Epic 47 (NFR-47-4) | l'exemple chiffré des comptes miroirs : chaque montant d'`EXEMPLE_PRESENTATION` (`reports_e2e.rs`, entre `// exemple-presentation:debut` et `:fin`) figure, comme jeton entier, dans le bloc `% exemple-presentation` du manuel utilisateur |
//! | G29 | #1507 (story 77-0) | les manuels coupés en chapitres : (a) chaque `\input` du maître désigne un chapitre existant ; (b) chaque chapitre est cité par un et un seul `\input` ; (c) un seul `\section` par chapitre ; (d) ni `\section` ni `\subsection` au maître ; (d bis) rien que des `\input`, des lignes vides ou de commentaire entre le premier `\input` et le `\clearpage` qui ouvre la fin du document ; (d ter) le `\section` d'un chapitre porte un `\label{sec:…}` sur sa ligne ou la suivante (#1920) ; (f) liste fermée des fichiers qui nomment un chemin de manuel ; (g) `docs/manual/chapitres.txt` et les fichiers concordent, sans doublon ni `\r` ; (h) aucun marqueur de conflit ; (i) l'ordre des `\input` est celui de la liste |
//! | G28 | Story tva1-3 | les tables des libellés de l'écran des réglages TVA (`vat-settings-labels.ts`) ont exactement les codes d'avertissement et de refus de `kesh-core`, chacun sa clé dans les quatre catalogues, aux variables déclarées par code |
//! | G30 | #1507 | la vitrine du README : chaque image citée (`![…](website/img/vitrine/…)` ou `src="…"`) existe, chaque image de `website/img/vitrine/` est citée, chacune est un PNG de 204 800 octets et 1600 px de large au plus ; trois images citées au moins ; plus de « Feuille de route » |
//! | G31 | #394 (tva1-1b) | les règles de l'écran des codes TVA (`vat-codes.rules.ts`) sont le miroir exact de `valider_code` et de `VatCodeKind::form_boxes()`, dans les deux sens ; genres à part déductible égaux à ceux de `valider_code`, et la part déductible par (genre, chiffre) ; le « chiffre requis » d'un code sans chiffre à catégorie posée — jugés sur un modèle Rust de la table des règles de l'écran, non sur le corps de `hasDeductible` ni de `chiffreOublie` (couverts par Vitest) ; Story 85-6b2 : `GENRES_A_AUTOLIQUIDATION` et `CHIFFRES_A_AUTOLIQUIDATION` (catégorie interdite) égalent ce que `valider_code` admet avec l'attribut d'autoliquidation |
//! | G31-bis | Story 85-7a (C-0-17) | le tableau `HORS_ASSUJETTISSEMENT` de l'écran du fournisseur de paiement (`vat-proposal.ts`) égale `CodeLu::exige_l_assujettissement`, pour chaque genre, catégorie et chiffre, absents ou posés |
//! | G32 | #394 (tva1-1b) | les tables de libellés des codes TVA ont exactement les valeurs de leur ensemble fermé, chacune sa clé dans les quatre catalogues : `VatCodeKind::ALL` et les chiffres de `form_boxes()` (`vat-codes-labels.ts`), `VatMethod::ALL` (`lib/shared/utils/vat-method-label.ts`, Story 81-6) |
//! | G33 | Epic 83 (83-2a) | les libellés du formulaire de décompte de la TVA, côté catalogue : (a) chaque chiffre de `CHIFFRES_DU_FORMULAIRE` a sa clé (`vat-codes-box-<n>` s'il est dans `CHIFFRES_COUVERTS`, sinon `vat-form-box-<n>`) dans les quatre catalogues ; (b) les totaux 399 et 479 de `kesh-report` ont leur `vat-form-box-<n>`, chaque `VatPeriodicity::ALL` son `vat-form-period-<kebab>` ; (c) chaque code de `CodeAvertissementFormulaire::ALL` a son titre (`cle_du_titre_d_avertissement`) sans variable ; (d) aucune clé `vat-form-box-` ni `vat-form-warning-` orpheline ; côté écran (83-2b) : (e) les clés de `VAT_FORM_BOX_LABELS` (`vat-form-labels.ts`) égalent les chiffres de `CHIFFRES_DU_FORMULAIRE` hors `CHIFFRES_COUVERTS` plus 399 et 479, dans les deux sens, et ses constantes de structure les `CHIFFRE_*` qu'elles reflètent ; (f) `VAT_FORM_WARNING_LABELS` égale `CodeAvertissementFormulaire::ALL` (ordre et suffixes de `cle_du_titre_d_avertissement`), `VAT_FORM_UNAVAILABLE_LABELS` égale `MotifFormulaireIndisponible::ALL`, chaque clé dans les quatre catalogues ; concordance (83-3b) : (g) `CONCORDANCE_KIND_LABELS`, `CONCORDANCE_REASON_LABELS`, `CONCORDANCE_STATUS_LABELS` (`vat-concordance-labels.ts`) égalent `GenreEcartConcordance::ALL`, `MotifNonCompte::ALL`, `StatutConcordance::ALL`, dans les deux sens, clés `vat-form-concordance-(kind|reason|status)-<valeur en minuscules, _ → ->` dans les quatre catalogues, sans orpheline ; méthodes simples (86-5b) : (h) chaque `VatMethod::ALL` a son titre du PDF (`vat-form-pdf-title` pour `effective`, `vat-form-pdf-title-<méthode en kebab>` sinon), sans clé `vat-form-pdf-title*` orpheline, les en-têtes `vat-form-column-net-rate`, `vat-form-column-flat-rate`, `vat-form-column-turnover-gross` et les libellés `vat-form-box-415-simple`, `vat-form-box-479-simple`, sans variable, dans les quatre catalogues |
//! | G34 | Epic 83 (83-5b) | les messages du fichier XML du décompte : (a) chaque code de la crate `kesh-vat` (`FindingCode`) a sa clé de repli (`cle_de_repli_de_la_crate`), chaque code de Kesh (`CodeKesh::ALL`) la sienne (`cle_de_kesh`), chaque couple (code, règle) que la crate émet sa clé de règle (`cle_de_regle`), dans les quatre catalogues ; (b) pour chaque constatation **provoquée** par `kesh_vat::generate` (`common/constats_xml.rs`), les variables de sa clé de règle sont un sous-ensemble de ses valeurs, et celles de la clé de repli de son code un sous-ensemble des valeurs communes à toutes les constatations provoquées du code ; celles d'une clé de Kesh, de `CodeKesh::params` ; (c) inventaire clos : chaque code de la crate (hors `CALCULATION_OVERFLOW`, exempté) et chaque couple du relevé sont provoqués ; (d) aucune clé `vat-xml-finding-` orpheline ; (e) les trois messages d'erreur `error-vat-xml-*` et `vat-xml-filename-corrective` sans variable |
//! | G35 | #1864 | le mot « exercice » ne se colle plus au nom d'un exercice cité : ni « l'exercice « { $name } » » (motif A) ni « exercice { $name } » sans guillemets (motif B) dans le catalogue `fr-CH` ; motif A aussi dans les replis de `errors.rs` (hors lignes `#[error(`, textes de journal) |
//! | G36 | #1921 | les chapitres des manuels ne disent pas que Kesh « ne comptabilise pas » les frais de rappel (garde négative sur les lignes qui les nomment) |
//! | G37 | — | le nombre de tables que l'écran, les catalogues, le manuel, le README et le site annoncent pour l'export de souveraineté : aucun, ou `TABLES_EXPORTEES.len()` |
//! | G38 | #1609 | un refus du bloc *Facture émise ailleurs* nomme le champ comme l'écran, dans les quatre langues, et non comme l'API |
//! | G39 | #173 | `ConnectInfo` ne se lit, dans `kesh-api`, que dans `middleware/adresse_client.rs` et au serveur MCP : une route prend l'adresse du client à `AdresseClient` |

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use regex::Regex;
use sha2::{Digest, Sha256};

#[path = "common/manuel.rs"]
mod manuel;
use manuel::normaliser;

#[path = "common/constats_xml.rs"]
mod constats_xml;

/// Racine du dépôt.
fn racine() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Lit un fichier du dépôt (chemin relatif à la racine) ; panique s'il est absent.
///
/// Un manuel coupé en chapitres (`docs/manual/fr/*-manual.tex`, story 77-0) se lit
/// **assemblé** ([`manuel::texte_manuel_assemble`]) : le nom du maître reste la clé de
/// toutes les gardes, le texte lu est celui du manuel entier.
fn lire(relatif: &str) -> String {
    let chemin = racine().join(relatif);
    if relatif.starts_with("docs/manual/fr/") && relatif.ends_with("-manual.tex") {
        return manuel::texte_manuel_assemble(&chemin);
    }
    std::fs::read_to_string(&chemin)
        .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()))
}

/// Jeton propre au **dernier** chapitre de chaque manuel coupé : présent dans ce fichier
/// de chapitre et dans le texte assemblé, il prouve que l'assemblage va jusqu'au bout.
const JETON_DERNIER_CHAPITRE: [(&str, &str); 2] = [
    ("utilisateur", "\\label{sec:glossaire-comptable}"),
    ("administration", "\\subsection{Support et communauté}"),
];

/// Les trois sources LaTeX des manuels français, avec leur nom.
///
/// Positif de lecture **permanent** des manuels coupés (story 77-0, D7, D17) : pour chacun,
/// le texte lu contient `\begin{document}`, le jeton de son dernier chapitre, et autant de
/// `\section{` que la liste fermée compte de chapitres pour lui ; chaque fichier de la liste
/// est lu et non vide. Tout se dérive de la liste : aucune taille n'est imposée.
fn manuels_fr() -> Vec<(&'static str, String)> {
    let manuels = [
        "docs/manual/fr/user-manual.tex",
        "docs/manual/fr/admin-manual.tex",
        "docs/manual/fr/marketing-brochure.tex",
        "docs/manual/fr/datasheet.tex",
    ];
    let lus: Vec<_> = manuels.iter().map(|m| (*m, lire(m))).collect();
    // Positif : chacun est bien un document LaTeX non vide.
    for (nom, texte) in &lus {
        assert!(texte.contains("\\begin{document}"), "{nom} lu à vide");
    }
    for (manuel_coupe, maitre) in manuel::MANUELS_COUPES {
        let texte = &lus.iter().find(|(n, _)| *n == maitre).unwrap().1;
        let chapitres = manuel::chapitres_de(manuel_coupe);
        assert!(
            !chapitres.is_empty(),
            "{manuel_coupe} : aucun chapitre listé"
        );
        assert_eq!(
            manuel::compter_sections(texte),
            chapitres.len(),
            "{maitre} : nombre de \\section lus ≠ nombre de chapitres de la liste"
        );
        for nom in &chapitres {
            let f = format!("{}/{nom}.tex", manuel::dossier_chapitres(manuel_coupe));
            assert!(
                !lire(&f).trim().is_empty(),
                "{f} lu à vide (chapitre de la liste)"
            );
        }
        let (_, jeton) = JETON_DERNIER_CHAPITRE
            .iter()
            .find(|(m, _)| *m == manuel_coupe)
            .unwrap();
        let dernier = format!(
            "{}/{}.tex",
            manuel::dossier_chapitres(manuel_coupe),
            chapitres.last().unwrap()
        );
        assert!(
            lire(&dernier).contains(jeton) && texte.contains(jeton),
            "{maitre} : le jeton {jeton} du dernier chapitre ({dernier}) n'est pas lu"
        );
    }
    // Aucun manuel fr n'échappe à la liste ci-dessus.
    let presents = std::fs::read_dir(racine().join("docs/manual/fr"))
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .extension()
                .and_then(|x| x.to_str())
                == Some("tex")
        })
        .count();
    assert_eq!(
        presents,
        manuels.len(),
        "un .tex de docs/manual/fr n'est pas gardé"
    );
    lus
}

/// Valeurs `fr-CH`, **lignes de continuation comprises** : une ligne qui commence par
/// un blanc prolonge la valeur de la clé précédente (jointe par une espace, sauf à une
/// valeur encore vide — forme bloc `clé =` puis lignes indentées). Toute autre ligne —
/// tête de clé, commentaire, ligne vide, `}` de clôture d'un sélecteur écrite en
/// colonne 0 — clôt la valeur sans s'y ajouter. Sans cela, une clé passée sur
/// plusieurs lignes serait lue tronquée à sa première ligne, et G9 rougirait sans
/// régression.
///
/// ⚠️ Trois analyseurs du même format, dans deux crates et un fichier TypeScript qui ne
/// partagent pas de code de test : celui-ci, `valeurs_brutes` (`kesh-i18n/src/loader.rs`)
/// et `valeurDuCatalogueFr` (Vitest G13). Ils appliquent **la même règle** (tête
/// `^([a-zA-Z][\w-]*) = ?(.*)$`, continuation indentée, jonction ci-dessus) depuis la
/// revue de code P2 (B2-4, E2-4, A-4), et **chacun a son anti-test-muet**, sur les
/// mêmes trois cas réels du catalogue : clé multiligne en forme bloc
/// (`email-password-reset-body`), clé suivante qui n'en hérite rien
/// (`auth-recovery-forgot-title`), `}` de sélecteur non ajouté
/// (`error-account-not-postable`). La règle n'est pas toute la syntaxe Fluent (termes
/// `-x`, attributs `.x` ne sont pas lus) : aucune clé gardée ne les emploie.
fn catalogue_fr() -> HashMap<String, String> {
    catalogue("fr-CH")
}

/// Le catalogue d'une locale (`fr-CH`, `de-CH`, `en-CH`, `it-CH`), lu par la même
/// règle que [`catalogue_fr`], qui n'en est que le cas `fr-CH` (Story 26-3, G20).
fn catalogue(locale: &str) -> HashMap<String, String> {
    let tete = Regex::new(r"^([a-zA-Z][\w-]*) = ?(.*)$").unwrap();
    let texte = lire(&format!("crates/kesh-i18n/locales/{locale}/messages.ftl"));
    let mut out: HashMap<String, String> = HashMap::new();
    let mut courante: Option<String> = None;
    for ligne in texte.lines() {
        if let Some(c) = tete.captures(ligne) {
            out.insert(c[1].to_string(), c[2].to_string());
            courante = Some(c[1].to_string());
        } else if ligne.starts_with([' ', '\t']) && !ligne.trim().is_empty() {
            if let Some(cle) = &courante {
                let v = out.get_mut(cle).unwrap();
                if !v.is_empty() {
                    v.push(' ');
                }
                v.push_str(ligne.trim());
            }
        } else {
            // Commentaire, ligne vide, `}` en colonne 0 : la valeur en cours est close.
            courante = None;
        }
    }
    assert!(out.len() > 100, "catalogue {locale} lu à vide");
    out
}

/// Anti-test-muet de [`catalogue_fr`] — les trois cas réels de la règle commune aux
/// trois analyseurs (même test dans `kesh-i18n` et dans le Vitest G13) : une clé en
/// forme bloc sur cinq lignes est lue entière et sans blanc de tête, la clé suivante
/// n'en hérite rien, et le `}` de clôture d'un sélecteur n'est pas ajouté.
#[test]
fn le_catalogue_fr_joint_les_continuations() {
    let fr = catalogue_fr();
    let corps = &fr["email-password-reset-body"];
    assert!(
        corps.starts_with("Vous avez demandé") && corps.ends_with("ignorez cet email."),
        "continuations non jointes, ou blanc de tête : {corps:?}"
    );
    assert_eq!(fr["auth-recovery-forgot-title"], "Mot de passe oublié");
    let selecteur = &fr["error-account-not-postable"];
    assert!(
        selecteur.ends_with("choisissez des comptes imputables."),
        "`}}` de sélecteur ajouté, ou variante perdue : {selecteur:?}"
    );
}

/// **G2** (#547) — le menu s'appelle « Paramètres » ; aucun texte ne renvoie aux « Réglages ».
///
/// ⚠️ Élargi en revue de code P1 (B-1) : la première version cherchait des **formes**
/// (`\emph{Réglages}`, `Réglages et`, `(Réglages)`, `dans les réglages`), et
/// `README.md:213` — « éditables (Réglages, Admin) » — passait entre elles. Désormais
/// le mot capitalisé « Réglages » est interdit **sous toute forme** dans les manuels,
/// le README et `.env.example` : aucun de ces textes ne l'emploie comme nom d'objet
/// (les noms d'objet assumés — entités du journal d'audit — vivent au catalogue).
#[test]
fn aucun_renvoi_au_menu_reglages() {
    for (nom, texte) in manuels_fr() {
        assert!(!texte.contains("Réglages"), "{nom} : « Réglages »");
    }
    let manuel = lire("docs/manual/fr/user-manual.tex");
    assert!(
        manuel.contains("\\emph{Paramètres}"),
        "user-manual.tex : positif"
    );

    let env = lire(".env.example");
    assert!(!env.contains("Réglages"), ".env.example : « Réglages »");
    assert!(env.contains("(Paramètres)"), ".env.example : positif");

    // Positif de lecture commun à G2, G5 et G7 (Story 77-33) : le titre de la vitrine,
    // qui ne dépend d'aucune puce (la puce « dans les Paramètres » est partie).
    let readme = lire("README.md");
    assert!(!readme.contains("Réglages"), "README.md : « Réglages »");
    assert!(
        !readme.contains("dans les réglages"),
        "README.md : dans les réglages"
    );
    assert!(
        readme.contains(README_POSITIF),
        "README.md : positif « {README_POSITIF} » absent (lecture à vide ?)"
    );
}

/// Positif de lecture du README commun à G2, G5 et G7 (Story 77-33, D7) : le titre de sa
/// partie « Ce que fait Kesh ».
const README_POSITIF: &str = "## Ce que fait Kesh";

/// **G4** (#488, #291) — Kesh livre trois plans (PME, indépendant, association),
/// choisis par le type d'organisation ; aucun plan « Sterchi » ni « KMU », aucun
/// import de plan ni de contacts.
#[test]
fn plans_comptables_reels() {
    let url = Regex::new(r"https?://\S+").unwrap();
    let kmu = Regex::new(r"\bKMU\b").unwrap();
    let mut sources = manuels_fr();
    sources.push(("README.md", lire("README.md")));
    sources.push((
        "docs/user-guide/fr/getting-started.md",
        lire("docs/user-guide/fr/getting-started.md"),
    ));
    for (nom, texte) in &sources {
        let sans_url = url.replace_all(texte, "");
        assert!(!texte.contains("Sterchi"), "{nom} : Sterchi");
        assert!(!kmu.is_match(&sans_url), "{nom} : KMU hors URL");
        assert!(
            !texte.contains("\\emph{Import CSV}"),
            "{nom} : \\emph{{Import CSV}}"
        );
        assert!(
            !texte.contains("import CSV custom"),
            "{nom} : import CSV custom"
        );
    }
    // Positifs : le texte neuf est là où on l'attend.
    assert!(lire("docs/manual/fr/user-manual.tex").contains("Kesh fournit trois plans comptables"));
    assert!(lire("docs/manual/fr/admin-manual.tex").contains("Kesh livre trois plans comptables"));
    assert!(
        lire("docs/user-guide/fr/getting-started.md")
            .contains("il détermine le plan comptable que Kesh met en place")
    );
}

/// Les trois plans livrés, lus par `kesh_core::chart_of_accounts::load_chart` (la
/// source, non une copie) : pour chaque langue (`fr`, `de`, `it`, `en`), numéro →
/// noms que les plans lui donnent, apostrophes typographiques ramenées à `'`.
fn plans_livres() -> HashMap<&'static str, HashMap<String, Vec<String>>> {
    use kesh_core::chart_of_accounts::load_chart;
    let mut out: HashMap<&'static str, HashMap<String, Vec<String>>> = HashMap::new();
    for org in ["Pme", "Independant", "Association"] {
        for e in load_chart(org).expect("plan livré") {
            for langue in ["fr", "de", "it", "en"] {
                let nom = apostrophes(e.name.get(langue).map_or("", String::as_str));
                out.entry(langue)
                    .or_default()
                    .entry(e.number.clone())
                    .or_default()
                    .push(nom);
            }
        }
    }
    // Positifs : les plans sont lus, et le trou des années est réel.
    let fr = &out["fr"];
    assert!(fr.contains_key("6940") && fr.contains_key("3100"));
    assert!(
        !fr.keys()
            .any(|n| n.len() == 4 && ("2001".."2100").contains(&n.as_str())),
        "un plan livré a un compte entre 2001 et 2099 : la garde le prendrait pour une année"
    );
    out
}

/// Ramène l'apostrophe typographique à l'apostrophe droite : un nom écrit
/// « Différences d’arrondi » est le même que celui du plan, « Différences d'arrondi ».
fn apostrophes(s: &str) -> String {
    s.replace('’', "'")
}

/// Premier mot de chaque nom de compte d'une langue : c'est ce qui fait reconnaître
/// la forme libre « NNNN Nom » sans prendre un montant ou un NPA pour un compte.
fn premiers_mots(noms: &HashMap<String, Vec<String>>) -> std::collections::HashSet<String> {
    noms.values()
        .flatten()
        .filter_map(|n| n.split_whitespace().next().map(str::to_string))
        .collect()
}

/// Un nombre de quatre chiffres **isolé** de `ligne` : `(numéro, décimales, début, fin)`.
///
/// Les bornes se lisent sur le caractère qui précède et celui qui suit, **sans les
/// consommer** (revue de code P2, E2-3) : dans `1000 1030`, les deux nombres sont lus.
/// Ne sont pas des comptes : un nombre collé à un chiffre, une lettre ASCII, `_`, une
/// apostrophe (séparateur de milliers), un `%` ; précédé de `.`, `,`, `:`, `#` ; ou d'un
/// `-` lui-même collé à un caractère alphanumérique (`ISO-8859`, `F-2026-0042`) ; ou
/// de `U+`, un point de code Unicode (`U+2212`, Story 49-1c) — un `+` seul ne borne rien.
/// `{` et `}` ne bornent plus rien (revue de code P2, B2-2) : `\textbf{3600}` est lu.
/// Une date ISO `NNNN-MM-JJ` n'est pas un compte, à condition que le mois soit
/// `01`-`12` et le jour `01`-`31` (Story 32-1a, #716, E6) : `1171-99-99` est lu.
/// Limite assumée : `2026-02-30` reste une date — la regex ne connaît pas la
/// longueur des mois.
fn nombres_isoles(ligne: &str) -> Vec<(String, String, usize, usize)> {
    static NOMBRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([1-9]\d{3})(\.\d+)?").unwrap());
    static DATE_ISO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])(\D|$)").unwrap());
    let mut out = Vec::new();
    for c in NOMBRE.captures_iter(ligne) {
        let m = c.get(0).unwrap();
        let mut avant = ligne[..m.start()].chars().rev();
        let precedent = avant.next();
        let exclu_avant = match precedent {
            None => false,
            Some('-') => avant.next().is_some_and(char::is_alphanumeric),
            // Story 49-1c (C-e491c-9) — un point de code `U+NNNN` (« le signe moins
            // U+2212 ») n'est pas un compte : `+` précédé de `U` exactement.
            Some('+') => avant.next() == Some('U'),
            Some(p) => p.is_ascii_digit() || p.is_ascii_alphabetic() || ".,'’:#_".contains(p),
        };
        let exclu_apres = ligne[m.end()..]
            .chars()
            .next()
            .is_some_and(|s| s.is_ascii_digit() || s.is_ascii_alphabetic() || "'’%_".contains(s));
        // Story 31-5 (#469, C-31-5-23) — une date ISO `NNNN-MM-JJ` (« entre
        // 1000-01-01 et 9999-12-31 ») n'est pas un compte : l'année est suivie
        // de `-MM-JJ` exactement.
        let date_iso = c.get(2).is_none() && DATE_ISO.is_match(&ligne[m.end()..]);
        if !exclu_avant && !exclu_apres && !date_iso {
            out.push((
                c[1].to_string(),
                c.get(2).map_or("", |d| d.as_str()).to_string(),
                m.start(),
                m.end(),
            ));
        }
    }
    out
}

/// Story 49-1c (C-e491c-9) — un point de code `U+NNNN` n'est pas un compte ; un `+`
/// qui ne suit pas `U` ne retire pas le nombre (`+2212`, `X+2212` restent lus).
#[test]
fn nombres_isoles_ne_prend_pas_un_point_de_code_pour_un_compte() {
    assert!(
        nombres_isoles("le signe moins «~−~» (U+2212), les flèches").is_empty(),
        "U+2212 est un point de code, non un compte"
    );
    for lu in ["solde +2212 au bilan", "X+2212 ici"] {
        let rendus: Vec<String> = nombres_isoles(lu).into_iter().map(|(n, ..)| n).collect();
        assert_eq!(
            rendus,
            vec!["2212".to_string()],
            "« {lu} » : le nombre doit être rendu"
        );
    }
}

/// Story 32-1a (#716, E6) — la reconnaissance d'une date ISO, fixée par des cas.
///
/// Négatifs : une date au mois `01`-`12` et au jour `01`-`31` n'est pas un compte
/// (aucun nombre rendu). Positifs : un mois ou un jour hors de ces bornes ne fait pas
/// d'une suite `NNNN-MM-JJ` une date, et le nombre est rendu comme compte possible.
/// Limite assumée : `2026-02-30` reste une date (la regex ne connaît pas la longueur
/// des mois).
#[test]
fn nombres_isoles_ne_prend_pour_date_que_des_mois_et_jours_bornes() {
    // #732 : les mois `10` et `11`, le jour `30`, une heure collée (`\D` borne le jour).
    for date in [
        "entre 1000-01-01 et 9999-12-31",
        "au 2026-02-28.",
        "2026-10-15",
        "2026-11-30",
        "2026-01-01T10:00",
    ] {
        assert!(
            nombres_isoles(date).is_empty(),
            "« {date} » : une date ISO n'est pas un compte, rendu {:?}",
            nombres_isoles(date)
        );
    }
    // #732 : le jour `00` (borne basse) et un jour à trois chiffres (le garde `(\D|$)`).
    for pas_une_date in [
        "1171-99-99",
        "1171-13-01",
        "1171-00-10",
        "1171-12-32",
        "1171-12-00",
        "1171-01-011",
    ] {
        let rendus: Vec<String> = nombres_isoles(pas_une_date)
            .into_iter()
            .map(|(n, ..)| n)
            .collect();
        assert_eq!(
            rendus,
            vec!["1171".to_string()],
            "« {pas_une_date} » n'est pas une date : le nombre doit être rendu"
        );
    }
}

/// Vrai si le nombre `[debut, fin)` de `ligne` est un **montant** (une devise le
/// précède ou le suit) ou un **NPA** (sans décimales, suivi d'un mot à majuscule qui
/// n'ouvre aucun nom de compte et qui termine le segment : `1003 Lausanne,`).
fn montant_ou_npa(
    ligne: &str,
    debut: usize,
    fin: usize,
    decimales: &str,
    premiers: &std::collections::HashSet<String>,
) -> bool {
    let blancs: &[char] = &[' ', '~', '\u{a0}'];
    let avant = ligne[..debut].trim_end_matches(blancs);
    let apres = ligne[fin..].trim_start_matches(blancs);
    if ["CHF", "Fr.", "EUR"].iter().any(|d| avant.ends_with(d))
        || ["CHF", "EUR", "francs"]
            .iter()
            .any(|d| apres.starts_with(d))
    {
        return true;
    }
    static NPA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^ (\p{Lu}[\p{L}-]+)(?:$|[,.;)}\\])").unwrap());
    decimales.is_empty()
        && NPA
            .captures(&ligne[fin..])
            .is_some_and(|c| !premiers.contains(&c[1]))
}

/// **G4-bis** (#488, revue de code P1, E-1/E-5 ; P2, E2-1, E2-3, B2-2, B2-3) — tout
/// numéro de compte que le manuel utilisateur, le guide de démarrage ou un **catalogue**
/// (quatre locales) cite **existe dans un des trois plans livrés**, et, quand il est
/// nommé, **sous le nom que ce plan lui donne**.
///
/// ⚠️ Pourquoi un inventaire, et non une liste de numéros interdits : l'exemple
/// « Association » faisait créer 3600/3601, absents des trois plans ; la relecture a
/// trouvé six autres numéros ou noms faux (1030, 4200 « Charges de personnel »,
/// 6500 « Entretien », 6997/7997, 3200 « Honoraires »), puis la revue P2 l'écran
/// *Comptes bancaires* (« 1020 Caisse, 1030 Banque », quatre locales), hors du
/// périmètre d'alors. Interdire ces formes-là laisserait passer la suivante ; la garde
/// inventorie donc les nombres de quatre chiffres isolés ([`nombres_isoles`]) et exige
/// que chacun soit un compte livré, **sauf** :
///
/// - les années 2001 à 2099 (aucun plan livré n'y a de compte, ce que la garde
///   vérifie) ;
/// - l'année d'une date ISO `NNNN-MM-JJ` (`9999-12-31`, Story 31-5) ;
/// - un montant : une devise (`CHF`, `Fr.`, `EUR`, `francs`) le précède ou le suit ;
/// - un NPA : nombre sans décimales suivi d'un mot à majuscule qui n'ouvre aucun nom de
///   compte et qui clôt le segment (`1003 Lausanne,` ; [`montant_ou_npa`]).
///
/// Un sous-compte (`3200.1`, `1020.001`) est un compte **à créer** : seul son parent
/// doit exister — le texte doit le dire à créer, ce que la garde ne lit pas.
///
/// Formes nommées contrôlées : `NNNN « Nom »`, `\texttt{NNNN Nom}`, `NNNN \emph{Nom}`,
/// `` `NNNN Nom` ``, `NNNN (Nom)`, les listes entre parenthèses `(NNNN Nom, NNNN Nom)`
/// (sans les années ni les devises), et la **forme libre** de G4-ter (`NNNN Mot`, quand
/// `Mot` ouvre un nom de compte de la langue). Les formes à guillemets ne valent que
/// pour le français ; un catalogue de/it/en n'est contrôlé que par la forme libre.
///
/// **Angles morts déclarés** :
/// - un numéro faux précédé d'un `-` collé à une lettre ou un chiffre (`1000-1030`,
///   `ISO-8859`) n'est pas lu ;
/// - un nombre de 1000 à 2000, ou de 2100 à 9999, écrit pour une année (« en 1999 »)
///   ou pour une borne (« de 1 à 5000 ») est pris pour un compte : rouge bruyant, le
///   message cite la ligne — 1000 (Caisse) passe, faux vert sans conséquence ;
/// - un NPA suivi d'un nom de localité en plusieurs mots (`2300 La Chaux-de-Fonds`) ou
///   d'un mot qui ouvre aussi un nom de compte rougit ; un numéro faux suivi d'un tel
///   mot à majuscule en fin de segment passe pour un NPA ;
/// - un montant sans devise adjacente (`1500.00` seul) est pris pour un compte.
#[test]
fn les_comptes_cites_en_exemple_existent_dans_les_plans_livres() {
    let plans = plans_livres();
    let noms = &plans["fr"];

    let nommes = [
        Regex::new(r"\b([1-9]\d{3}) « ([^»]+?) »").unwrap(),
        Regex::new(r"\\texttt\{([1-9]\d{3}) ([^}]+)\}").unwrap(),
        Regex::new(r"\b([1-9]\d{3}) \\emph\{([^}]+)\}").unwrap(),
        Regex::new(r"`([1-9]\d{3}) ([^`]+)`").unwrap(),
        Regex::new(r"\b([1-9]\d{3}) \((\p{Lu}[^()\d]*)\)").unwrap(),
    ];
    let parentheses = Regex::new(r"\(([^()]*)\)").unwrap();
    let element = Regex::new(r"^([1-9]\d{3}) (\p{Lu}[^«»]*)$").unwrap();

    let mut vus = 0;
    let mut nommes_vus = 0;
    let mut catalogues_vus = 0;
    let fichiers = [
        ("docs/manual/fr/user-manual.tex", "fr"),
        ("docs/user-guide/fr/getting-started.md", "fr"),
        ("crates/kesh-i18n/locales/fr-CH/messages.ftl", "fr"),
        ("crates/kesh-i18n/locales/de-CH/messages.ftl", "de"),
        ("crates/kesh-i18n/locales/it-CH/messages.ftl", "it"),
        ("crates/kesh-i18n/locales/en-CH/messages.ftl", "en"),
    ];
    for (nom_fichier, langue) in fichiers {
        let premiers = premiers_mots(&plans[langue]);
        let texte = lire(nom_fichier);
        let catalogue = nom_fichier.ends_with(".ftl");
        for ligne in texte.lines() {
            for (n, decimales, debut, fin) in nombres_isoles(ligne) {
                if ("2001".."2100").contains(&n.as_str())
                    || montant_ou_npa(ligne, debut, fin, &decimales, &premiers)
                {
                    continue;
                }
                assert!(
                    noms.contains_key(&n),
                    "{nom_fichier} : compte {n}{decimales} absent des trois plans livrés : {ligne}"
                );
                vus += 1;
                if catalogue {
                    catalogues_vus += 1;
                }
            }
            nommes_vus += controler_forme_libre(nom_fichier, ligne, &plans[langue], &premiers);
            if langue != "fr" {
                continue;
            }
            let mut controler = |n: &str, nom: &str| {
                let livres = noms
                    .get(n)
                    .unwrap_or_else(|| panic!("{nom_fichier} : compte {n} absent : {ligne}"));
                let nom = apostrophes(nom.trim());
                assert!(
                    livres.contains(&nom),
                    "{nom_fichier} : {n} « {nom} » — les plans livrés le nomment {livres:?}"
                );
                nommes_vus += 1;
            };
            for re in &nommes {
                for c in re.captures_iter(ligne) {
                    controler(&c[1], &c[2]);
                }
            }
            for p in parentheses.captures_iter(ligne) {
                for item in p[1].split(", ") {
                    if let Some(c) = element.captures(item.trim()) {
                        let (n, nom) = (&c[1], c[2].trim());
                        if ("2001".."2100").contains(&n) || ["CHF", "EUR", "Fr."].contains(&nom) {
                            continue;
                        }
                        controler(n, nom);
                    }
                }
            }
        }
    }
    assert!(vus > 30, "numéros de compte lus : {vus}");
    assert!(nommes_vus > 20, "comptes nommés lus : {nommes_vus}");
    // Les catalogues citent l'écran Comptes bancaires (1010, 1020, 1020.001, 1020),
    // dans chacune des quatre locales : lus, ils ne sont pas lus à vide.
    assert!(
        catalogues_vus >= 16,
        "numéros lus dans les catalogues : {catalogues_vus}"
    );
}

/// Forme libre « NNNN Mot » d'une ligne : quand `Mot` ouvre un nom de compte de la
/// langue (`Caisse`, `Banque`, `Kasse`…), le numéro doit exister et l'un de ses noms
/// doit commencer par ce mot. Rend le nombre de formes contrôlées.
///
/// ⚠️ C'est ce qui ne prend ni un montant (« 1500 CHF »), ni un NPA (« 1003 Lausanne »),
/// ni une année pour un compte : `CHF`, `Lausanne` n'ouvrent aucun nom de compte.
/// Angle mort déclaré : un numéro faux suivi d'un mot qui n'ouvre aucun nom de compte
/// (« 1030 BCV ») n'est pas contrôlé ici — il l'est par l'inventaire de G4-bis là où
/// celui-ci s'applique.
fn controler_forme_libre(
    nom_fichier: &str,
    ligne: &str,
    noms: &HashMap<String, Vec<String>>,
    premiers: &std::collections::HashSet<String>,
) -> usize {
    static MOT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ ([\p{L}'’]+)").unwrap());
    let mut controles = 0;
    for (n, decimales, _, fin) in nombres_isoles(ligne) {
        if !decimales.is_empty() || ("2001".."2100").contains(&n.as_str()) {
            continue;
        }
        let Some(c) = MOT.captures(&ligne[fin..]) else {
            continue;
        };
        let m = apostrophes(&c[1]);
        if !premiers.contains(&m) {
            continue;
        }
        let livres = noms.get(&n).unwrap_or_else(|| {
            panic!("{nom_fichier} : compte {n} « {m} … » absent des trois plans livrés : {ligne}")
        });
        assert!(
            livres
                .iter()
                .any(|l| l.split_whitespace().next() == Some(m.as_str())),
            "{nom_fichier} : {n} « {m} … » — les plans livrés le nomment {livres:?} : {ligne}"
        );
        controles += 1;
    }
    controles
}

/// Fichiers d'une arborescence du dépôt dont le nom satisfait `garder`, récursivement.
fn fichiers_sous(relatif: &str, garder: &dyn Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut pile = vec![racine().join(relatif)];
    let mut out = Vec::new();
    while let Some(dossier) = pile.pop() {
        for e in std::fs::read_dir(&dossier)
            .unwrap_or_else(|e| panic!("lecture de {}: {e}", dossier.display()))
        {
            let chemin = e.unwrap().path();
            let nom = chemin.file_name().unwrap().to_string_lossy().into_owned();
            if chemin.is_dir() {
                if nom != "node_modules" && nom != "target" {
                    pile.push(chemin);
                }
            } else if garder(&nom) {
                out.push(chemin);
            }
        }
    }
    out
}

/// **G4-ter** (#488, revue de code P2, E2-1) — la forme libre « NNNN Nom » de compte
/// ([`controler_forme_libre`]) est juste **partout où un texte la porte** hors des
/// fichiers de G4-bis : manuels d'administration et brochure, README, guide d'API, et
/// le code — replis Svelte et TypeScript, doc-comments et replis Rust.
///
/// ⚠️ Pourquoi la forme libre seule, et non l'inventaire de G4-bis : le code et le
/// manuel d'administration sont pleins de nombres de quatre chiffres qui ne sont pas
/// des comptes (ports, codes MariaDB, montants de test) ; l'inventaire y serait une
/// liste d'exceptions. La forme libre, elle, ne se déclenche que sur un mot qui ouvre
/// un nom de compte. Les replis frontend des clés de l'écran *Comptes bancaires* sont
/// en outre tenus égaux au catalogue par G13, que G4-bis lit en entier.
///
/// Exclus : les tests (`*.test.ts`, `*.spec.ts`, `tests/`) et
/// `crates/kesh-db/src/test_fixtures.rs`, dont les comptes (« 1100 Banque »,
/// « 2000 Capital ») sont des données de test arbitraires, non un texte montré.
#[test]
fn la_forme_libre_nnnn_nom_est_juste_partout() {
    let plans = plans_livres();
    let premiers = premiers_mots(&plans["fr"]);
    // Les documents se lisent par `lire()`, qui assemble un manuel coupé en chapitres
    // (story 77-0, D7) ; le code, fichier par fichier.
    let mut textes: Vec<(String, String)> = [
        "docs/manual/fr/admin-manual.tex",
        "docs/manual/fr/marketing-brochure.tex",
        "README.md",
        "docs/api-external.md",
    ]
    .iter()
    .map(|r| (racine().join(r).display().to_string(), lire(r)))
    .collect();
    // Positif de lecture (D7) : le manuel d'administration est lu entier — autant de
    // `\section{` que la liste fermée compte de chapitres pour lui.
    assert_eq!(
        manuel::compter_sections(&textes[0].1),
        manuel::chapitres_de("administration").len(),
        "G4-ter — admin-manual.tex lu sans ses chapitres"
    );
    let mut sources: Vec<PathBuf> = Vec::new();
    sources.extend(fichiers_sous("frontend/src", &|n| {
        (n.ends_with(".svelte") || n.ends_with(".ts"))
            && !n.ends_with(".test.ts")
            && !n.ends_with(".spec.ts")
    }));
    let rust = fichiers_sous("crates", &|n| n.ends_with(".rs") && n != "test_fixtures.rs");
    let rust: Vec<_> = rust
        .into_iter()
        .filter(|p| !p.components().any(|c| c.as_os_str() == "tests"))
        .collect();
    assert!(rust.len() > 100, "sources Rust lues : {}", rust.len());
    sources.extend(rust);
    for chemin in &sources {
        let texte = std::fs::read_to_string(chemin)
            .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()));
        textes.push((chemin.display().to_string(), texte));
    }
    let mut controles = 0;
    for (nom, texte) in &textes {
        for ligne in texte.lines() {
            controles += controler_forme_libre(nom, ligne, &plans["fr"], &premiers);
        }
    }
    // Positif : le repli Svelte de l'écran Comptes bancaires et les doc-comments
    // corrigés en P2 (`errors.rs`, `bank_account.rs`) portent la forme.
    assert!(
        controles >= 6,
        "formes « NNNN Nom » contrôlées : {controles}"
    );
}

/// **G5** (#458, refs #459) — aucun processus ne surveille le dossier d'import :
/// l'import se lance depuis l'écran.
///
/// ⚠️ Le jour où #459 automatisera l'import, la phrase « L'import ne se déclenche
/// pas tout seul » du manuel utilisateur deviendra fausse : l'inverser avec ce test.
#[test]
fn aucun_dossier_surveille() {
    for (nom, texte) in manuels_fr() {
        assert!(
            !texte.contains("dossier surveillé"),
            "{nom} : dossier surveillé"
        );
    }
    assert!(
        lire("docs/manual/fr/user-manual.tex").contains("L'import ne se déclenche pas tout seul")
    );

    let env = lire(".env.example");
    assert!(
        !env.contains("dossier surveillé"),
        ".env.example : dossier surveillé"
    );
    assert!(env.contains("KESH_INBOX_DIR"), ".env.example : positif");

    let readme = lire("README.md");
    // Sans exemption : l'import passe par `POST /api/v1/inbox-import`, lancé depuis
    // l'écran (revue de code P1, B-2, C-15-14-44). Le positif est le titre commun de la
    // vitrine (Story 77-33) : la puce « import lancé depuis l'écran » est partie.
    assert!(
        !readme.contains("dossier surveillé"),
        "README.md : dossier surveillé"
    );
    assert!(
        readme.contains(README_POSITIF),
        "README.md : positif « {README_POSITIF} » absent (lecture à vide ?)"
    );
}

/// **G6** (#449) — la fermeture KF-036 (#167) est livrée depuis la v0.10.0 ; aucun
/// texte ne l'annonce encore à venir ni ne renvoie à une section `[Unreleased]`,
/// qui se renomme à chaque release.
///
/// Les interdits valent pour les deux textes. L'encadré « Dans quelle version », qui
/// cite la v0.10.0, n'est exigé que du guide de l'API : le corps du manuel ne porte plus
/// de version (Story 77-22a). Pour le manuel, le positif de lecture est le code du refus
/// d'administration, tel que LaTeX l'écrit.
#[test]
fn la_faille_kf036_n_est_pas_annoncee_ouverte() {
    for nom in ["docs/api-external.md", "docs/manual/fr/admin-manual.tex"] {
        let texte = lire(nom);
        for interdit in [
            "Unreleased",
            "n'est **pas** dans la v0.9.0",
            "n'est pas dans la v0.9.0",
            "Pas dans celle que décrit ce manuel",
        ] {
            assert!(!texte.contains(interdit), "{nom} : « {interdit} »");
        }
    }

    let guide = lire("docs/api-external.md");
    let mut vus = 0;
    for (i, _) in guide.match_indices("Dans quelle version") {
        let debut = guide[..i].rfind('\n').map_or(0, |n| n + 1);
        let fin = guide[i..].find("\n\n").map_or(guide.len(), |n| i + n);
        assert!(
            guide[debut..fin].contains("v0.10.0"),
            "docs/api-external.md : « Dans quelle version » sans v0.10.0 : {}",
            &guide[debut..fin]
        );
        vus += 1;
    }
    assert!(
        vus > 0,
        "docs/api-external.md : « Dans quelle version » absent"
    );

    // `\allowbreak` n'est qu'une coupure de ligne permise dans le code.
    let manuel = lire("docs/manual/fr/admin-manual.tex").replace("\\allowbreak ", "");
    assert!(
        manuel.contains(r"403 API\_KEY\_ADMIN\_FORBIDDEN"),
        "manuel d'administration : refus d'administration absent (lecture à vide ?)"
    );
}

/// **G7** (#432) — toute référence `#N` du README est un lien vers l'issue `N`.
///
/// Depuis la Story 77-33, le README ne cite plus d'issue : le positif de lecture est le
/// titre commun de la vitrine ([`README_POSITIF`]), non plus « au moins un lien ».
#[test]
fn references_d_issues_du_readme_sont_des_liens() {
    let readme = lire("README.md");
    assert!(
        readme.contains(README_POSITIF),
        "README.md : positif « {README_POSITIF} » absent (lecture à vide ?)"
    );
    let lien =
        Regex::new(r"\[#(\d+)\]\(https://github\.com/guycorbaz/kesh/issues/(\d+)\)").unwrap();
    for c in lien.captures_iter(&readme) {
        assert_eq!(&c[1], &c[2], "lien vers une autre issue : {}", &c[0]);
    }
    let reste = lien.replace_all(&readme, "");
    let nue = Regex::new(r"#\d+").unwrap();
    let nues: Vec<_> = nue.find_iter(&reste).map(|m| m.as_str()).collect();
    assert!(nues.is_empty(), "références d'issue sans lien : {nues:?}");
}

/// **G9** (#569, #547) — chaque repli Rust égale la valeur fr-CH de sa clé.
///
/// Table fermée (fichier → clés, nombre de sites, paramètres). La comparaison se fait
/// après normalisation des continuations de chaîne Rust (`\` en fin de ligne, saut de
/// ligne et blancs de tête retirés) : un repli écrit sur plusieurs lignes est juste.
///
/// Un repli **paramétré** (`format!`) se compare à la valeur du catalogue dont chaque
/// variable Fluent est réécrite en variable Rust (`{ $name }` → `{fiscal_year_name}`) :
/// revue de code P2 (A-1, E2-7), qui y a fait entrer les deux replis de la famille
/// `LATER_FISCAL_YEAR_CLOSED` — restés à la formule non bornée et aux apostrophes
/// droites, faute d'être comparés.
#[test]
fn les_replis_rust_suivent_le_catalogue() {
    const NOM: &[(&str, &str)] = &[("{ $name }", "{fiscal_year_name}")];
    const DEVISES: &[(&str, &str)] = &[("{ $currencies }", "{currencies}")];
    const CHAMP: &[(&str, &str)] = &[("{ $field }", "{nom}")];
    const CHAMP_MAX: &[(&str, &str)] = &[("{ $field }", "{nom}"), ("{ $max }", "{maximum}")];
    // Story 32-5c (refs #723) — les refus des routes de gestion du serveur MCP.
    const PORTEE: &[(&str, &str)] = &[("{ $scope }", "{portee}")];
    const ENTREE: &[(&str, &str)] = &[("{ $entry }", "{entree}")];
    const ENTREE_ATTENDU: &[(&str, &str)] =
        &[("{ $entry }", "{entree}"), ("{ $expected }", "{attendu}")];
    // Story 35-2a (#955, #964) — le caractère refusé, une longueur, un code pays.
    const CARACTERE: &[(&str, &str)] = &[("{ $car }", "{car}"), ("{ $point }", "{point}")];
    const LONGUEUR: &[(&str, &str)] = &[("{ $max }", "{max}"), ("{ $got }", "{got}")];
    const PAYS: &[(&str, &str)] = &[("{ $code }", "{code}")];
    // Story 87-6a1 (AC-1) — le code TVA d'un différé incohérent, gardé tel quel au
    // repli (remplacé au site) : contrôlé dans les quatre catalogues.
    const CODE: &[(&str, &str)] = &[("{ $code }", "{ $code }")];
    // Story 71-3 (#1102) — le code pays d'un IBAN étranger, nommé `pays`.
    const PAYS_IBAN: &[(&str, &str)] = &[("{ $pays }", "{pays}")];
    // Story 71-2b (#1339, revue P1 M1) — la cause du refus d'un profil d'import bancaire.
    const RAISON: &[(&str, &str)] = &[("{ $reason }", "{reason}")];
    // Story 49-4a (#1364), fix-1374 (D11) — la ligne refusée à la validation : son rang, le
    // début de son texte, ses lignes imprimées et celles d'une page.
    const LIGNE_HORS_PAGE: &[(&str, &str)] = &[
        ("{ $ligne }", "{ligne}"),
        ("{ $extrait }", "{extrait}"),
        ("{ $besoin }", "{besoin}"),
        ("{ $place }", "{place}"),
    ];
    // Story 47-5 — les comptes sources d'un compte miroir, et ceux qui sont archivés.
    const SOURCES: &[(&str, &str)] = &[("{ $sources }", "{sources}")];
    const ARCHIVEES: &[(&str, &str)] = &[("{ $archived }", "{archived}")];
    type Cles = &'static [(&'static str, usize, &'static [(&'static str, &'static str)])];
    const TABLE: [(&str, Cles); 9] = [
        // Story 31-5 (#469, C-31-5-15) — les six refus du journal d'audit.
        (
            "crates/kesh-api/src/routes/audit_log.rs",
            &[
                ("audit-log-query-error-date-range-inverted", 1, &[]),
                ("audit-log-query-error-date-invalid", 1, CHAMP),
                ("audit-log-query-error-date-out-of-range", 1, CHAMP),
                ("audit-log-query-error-entity-id-not-positive", 1, &[]),
                ("audit-log-query-error-entity-id-without-type", 1, &[]),
                ("audit-log-query-error-code-too-long", 1, CHAMP_MAX),
            ],
        ),
        (
            "crates/kesh-api/src/errors.rs",
            &[
                ("settlement-cancel-blocked-fiscal-year-closed", 1, &[]),
                // Story 30-1a (#686, AC-a6, T-a13) — le texte « rapproché »,
                // vrai sur la fiche client comme sur la fiche fournisseur.
                ("settlement-cancel-blocked-bank-match", 1, &[]),
                // Story 102-2 (#1924) — les six refus « compte non désigné » : un
                // administrateur désigne le compte, le Comptable le lui demande.
                ("error-rounding-account-not-configured", 1, &[]),
                ("error-rounding-account-not-configured-issuance", 1, &[]),
                ("error-write-off-account-not-configured-discount", 1, &[]),
                ("error-write-off-account-not-configured-bank-fees", 1, &[]),
                ("error-write-off-account-not-configured-bad-debt", 1, &[]),
                ("error-write-off-account-not-configured-rounding", 1, &[]),
                ("reconciliation-cancel-blocked-fiscal-year-closed", 1, &[]),
                (
                    "supplier-invoices-cancel-blocked-fiscal-year-closed",
                    1,
                    &[],
                ),
                ("error-invoice-pdf-header-overflow", 1, &[]),
                // Story 35-2b (#955, revue P1 B1) — un seul site : la fonction
                // `message_trop_de_lignes_pdf`, commune à la route et au lot ; phrase
                // neutre, sans argument depuis fix-1374 (D11).
                ("error-invoice-too-many-lines-for-pdf", 1, &[]),
                // Story 49-4a (#1364, AC8) — un seul site : `message_lignes_hors_page`.
                ("error-invoice-lines-do-not-fit-pdf", 1, LIGNE_HORS_PAGE),
                // Story 15-1a2-0 (#518) — le rang 2 bis, un bras par famille, et
                // le message neutre de `LETTERING_IS_DOCUMENT` (validation P1, R-2).
                ("settlement-cancel-blocked-lettering-closed", 1, &[]),
                ("reconciliation-cancel-blocked-lettering-closed", 1, &[]),
                ("supplier-invoices-cancel-blocked-lettering-closed", 1, &[]),
                ("error-lettering-is-document", 1, &[]),
                // Story 70-1c (#1832, DP18) — les deux refus de droit sur l'historique des
                // prix, et le 409 de date prise, réécrit pour valoir aux deux rôles.
                ("error-product-price-past-forbidden", 1, &[]),
                ("error-product-price-today-locked", 1, &[]),
                // Story 70-1b-4 (#1832, F3) — remplacer un prix qui n'est pas du jour.
                ("error-product-price-not-today", 1, &[]),
                ("error-product-price-date-taken", 1, &[]),
                // Story 43-6 (#823, #1167) — le refus de la réimputation d'une
                // facture réglée en groupe ; l'écran affiche ce message tel quel.
                ("error-project-reassignment-grouped-settlement", 1, &[]),
                ("error-contact-client-has-invoices", 1, &[]),
                // Story 36-19 (#1200, AC11) — le bras de
                // `DefaultInvoiceAccountsUnavailable`, qu'aucune route n'atteint.
                ("error-default-invoice-accounts-unavailable", 1, &[]),
                ("error-fiscal-year-create-later-closed", 1, NOM),
                // Story 87-2a (AC-18) — le différé de TVA incohérent, un seul site : le
                // bras de `VatDeferredBalanceInconsistent` ; et le compte de TVA due du
                // transfert égal à la créance.
                // Story 87-6a1 (AC-1) — une clé par (pièce, motif), un seul site
                // chacune (`texte_differe_incoherent`) ; le repli garde `{ $code }`,
                // remplacé au site.
                ("invoices-settlement-vat-deferred-inconsistent", 1, CODE),
                (
                    "invoices-settlement-vat-deferred-inconsistent-negative-remaining",
                    1,
                    CODE,
                ),
                (
                    "invoices-settlement-vat-deferred-inconsistent-tax-without-base",
                    1,
                    CODE,
                ),
                (
                    "invoices-settlement-vat-deferred-inconsistent-base-without-tax",
                    1,
                    CODE,
                ),
                (
                    "invoices-settlement-vat-deferred-inconsistent-several-deferred-accounts",
                    1,
                    CODE,
                ),
                (
                    "invoices-settlement-vat-deferred-inconsistent-wrong-side",
                    1,
                    CODE,
                ),
                (
                    "invoices-settlement-vat-deferred-inconsistent-grouped-settlement",
                    1,
                    CODE,
                ),
                ("supplier-invoices-pay-vat-deferred-inconsistent", 1, CODE),
                (
                    "supplier-invoices-pay-vat-deferred-inconsistent-negative-remaining",
                    1,
                    CODE,
                ),
                (
                    "supplier-invoices-pay-vat-deferred-inconsistent-tax-without-base",
                    1,
                    CODE,
                ),
                (
                    "supplier-invoices-pay-vat-deferred-inconsistent-base-without-tax",
                    1,
                    CODE,
                ),
                (
                    "supplier-invoices-pay-vat-deferred-inconsistent-several-deferred-accounts",
                    1,
                    CODE,
                ),
                (
                    "error-settlement-vat-payable-account-is-receivable",
                    1,
                    &[("{ $account }", "{account}")],
                ),
                // Story 87-6b, texte raccourci à la 87-7a — les refus fournisseur
                // d'une pièce transitionnée : un même texte, deux sites (la
                // dévalidation d'une facture client a le sien, 87-7b2).
                (
                    "supplier-invoices-cancel-blocked-vat-transition-posted-for-piece",
                    2,
                    &[],
                ),
                (
                    "error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece",
                    2,
                    &[],
                ),
                // Story 94-8 (#1864) — le refus de clôture sous un exercice plus ancien resté
                // ouvert : un seul site, au repli aux apostrophes typographiques du catalogue.
                ("error-fiscal-year-close-earlier-open", 1, NOM),
                ("error-later-fiscal-year-closed", 1, NOM),
                // Story 58-4 (#1049, #908) — l'apostrophe typographique du solde
                // d'ouverture, et les dates du verrou au format suisse.
                (
                    "error-opening-complement-retained-earnings-line",
                    1,
                    &[("{ $account }", "{account}")],
                ),
                (
                    "journal-entries-period-locked",
                    1,
                    &[
                        ("{ $lockedThrough }", "{verrou}"),
                        ("{ $attempted }", "{tentee}"),
                    ],
                ),
                // Story 88-1b (AC-2) — le refus `ACCOUNT_FROZEN`, une clé par
                // niveau, un seul site chacune (`account_frozen_message`).
                (
                    "journal-entries-account-frozen-full",
                    1,
                    &[
                        ("{ $accountNumber }", "{numero}"),
                        ("{ $frozenThrough }", "{borne}"),
                        ("{ $attempted }", "{tentee}"),
                    ],
                ),
                (
                    "journal-entries-account-frozen-amounts",
                    1,
                    &[
                        ("{ $accountNumber }", "{numero}"),
                        ("{ $frozenThrough }", "{borne}"),
                        ("{ $attempted }", "{tentee}"),
                    ],
                ),
                // Story 84-2 (AC-12) — les trois refus d'un décompte de TVA
                // déposé, un seul site chacun (`vat_freeze_message`).
                (
                    "journal-entries-vat-return-frozen",
                    1,
                    &[("{ $periodStart }", "{debut}"), ("{ $periodEnd }", "{fin}")],
                ),
                (
                    "journal-entries-vat-period-filed",
                    1,
                    &[
                        ("{ $periodStart }", "{debut}"),
                        ("{ $periodEnd }", "{fin}"),
                        ("{ $attempted }", "{tentee}"),
                    ],
                ),
                (
                    "vat-rate-frozen",
                    1,
                    &[
                        ("{ $periodStart }", "{debut}"),
                        ("{ $periodEnd }", "{fin}"),
                        ("{ $entryDate }", "{jour}"),
                    ],
                ),
                // Story 37-1 (D-CR7-2) — un seul site,
                // `later_fiscal_year_mono_currency_response`.
                ("error-fiscal-year-create-later-mono-currency", 1, NOM),
                // Story 29-1b (#232) — les deux refus de la contre-passation au
                // début de l'exercice suivant.
                ("error-next-fiscal-year-missing", 1, NOM),
                ("error-next-fiscal-year-closed", 1, NOM),
                // Story 82-1a (#396, revue de code P1, L1) — les vingt refus de
                // l'assistant de TVA, un seul site chacun (`vat_assistant_refusal`).
                ("error-vat-assistant-code-not-found", 1, &[]),
                ("error-vat-assistant-code-required", 1, &[]),
                ("error-vat-assistant-code-kind-mismatch-purchase", 1, &[]),
                ("error-vat-assistant-code-kind-mismatch-sale", 1, &[]),
                ("error-vat-assistant-no-tax-line-not-registered", 1, &[]),
                ("error-vat-assistant-no-tax-line-year-not-set", 1, &[]),
                ("error-vat-assistant-no-tax-line-method", 1, &[]),
                ("error-vat-assistant-no-tax-line-no-rate-category", 1, &[]),
                (
                    "error-vat-assistant-rate-missing",
                    1,
                    &[("{ $category }", "{categorie}")],
                ),
                ("error-vat-assistant-vat-not-below-gross", 1, &[]),
                (
                    "error-vat-assistant-tax-account-not-configured-purchase",
                    1,
                    &[],
                ),
                (
                    "error-vat-assistant-tax-account-not-configured-sale",
                    1,
                    &[],
                ),
                (
                    "error-vat-assistant-tax-account-wrong-role-purchase",
                    1,
                    &[],
                ),
                ("error-vat-assistant-tax-account-wrong-role-sale", 1, &[]),
                ("error-vat-assistant-tax-account-as-line", 1, &[]),
                ("error-vat-assistant-line-code-inactive", 1, &[]),
                ("error-vat-assistant-line-not-registered", 1, &[]),
                ("error-vat-assistant-line-year-not-set", 1, &[]),
                ("error-vat-assistant-line-code-not-valid-for-method", 1, &[]),
                ("error-vat-assistant-line-base-line-on-vat-account", 1, &[]),
                // Story 27-1 (#632) — revue de code P1, E4 : les trois
                // replis neufs ou modifiés de la suppression d'import.
                ("error-api-key-operation-forbidden", 1, &[]),
                (
                    "bank-import-errors-has-reconciled-transactions",
                    1,
                    &[("{ $count }", "{reconciled_count}")],
                ),
                ("bank-accounts-errors-has-transactions", 1, &[]),
                // Story 27-1 — revue de code P2, E-P2-3 : les trois messages de
                // la 26-1 qu'assertent les tests `ubs_*` de `bank_imports_e2e`.
                // H2 y charge le catalogue `fr-CH` pour tout le processus : sous
                // `cargo test` ces tests lisent le catalogue, sous nextest le
                // repli — les deux doivent rester égaux.
                ("bank-import-csv-errors-amount-sign-refused-profile", 1, &[]),
                (
                    "bank-import-csv-errors-amount-sign-refused-lines",
                    1,
                    &[("{ $count }", "{total_errors}")],
                ),
                (
                    "bank-import-csv-errors-header-skips-data",
                    1,
                    &[("{ $line }", "{line}")],
                ),
                // Story 71-2b (#1339, revue P1 M1) — la cause du refus d'un profil.
                ("bank-import-csv-errors-profile-invalid", 1, RAISON),
                // Story 27-2 (#624) — le refus de devise, chemin CSV compris.
                ("bank-import-errors-unsupported-currency", 1, &[]),
                ("bank-import-csv-errors-mixed-currencies", 1, DEVISES),
                // Story 27-3 (#626) — refus d'une empreinte d'aperçu périmée.
                ("bank-import-errors-preview-stale", 1, &[]),
                // Story v016-2a (#816) — les quatre refus de la saisie manuelle.
                ("bank-import-manual-errors-invalid", 1, &[]),
                ("bank-import-manual-errors-unbalanced", 1, &[]),
                ("bank-import-manual-errors-duplicate-lines", 1, &[]),
                ("bank-import-manual-errors-opening-balance-gap", 1, &[]),
                // Story 28-5a (#526) — refus de l'annulation d'un rejet.
                ("reconciliation-errors-transaction-not-rejected", 1, &[]),
                // Story 29-8 (#670) — refus du rattachement à un règlement.
                ("reconciliation-errors-settlement-not-linkable", 1, &[]),
                // Story v017-3a (#671) — refus du rattachement à une écriture.
                ("reconciliation-errors-entry-not-linkable", 1, &[]),
                // Story 28-4a (#642) — le compte bancaire clos : les cinq clés
                // neuves, et le message du principal qui ne s'archive pas
                // (« ni archivé ni clos »).
                ("bank-accounts-errors-closed", 1, &[]),
                ("bank-accounts-errors-not-closed", 1, &[]),
                ("bank-accounts-errors-cannot-close-primary", 1, &[]),
                ("bank-accounts-errors-has-pending-transactions", 1, &[]),
                ("bank-accounts-errors-has-open-payment-batches", 1, &[]),
                ("bank-accounts-errors-cannot-archive-primary", 1, &[]),
                // Story v017-3b (#687) — une ligne de facture fournisseur qui
                // n'est pas au centime.
                (
                    "supplier-invoices-errors-line-not-in-centimes",
                    1,
                    &[("{ $line }", "{line}"), ("{ $lineTotal }", "{line_total}")],
                ),
                // Story 111-1 (#825) — les deux refus de débordement de la facture
                // fournisseur (appel direct) : même texte que les plafonds de la route.
                (
                    "supplier-invoices-errors-line-out-of-range",
                    1,
                    &[("{ $line }", "{line}")],
                ),
                ("supplier-invoices-errors-total-out-of-range", 1, &[]),
                // Story 35-3 (#537) — le compte désigné retypé : la phrase par
                // compte, la phrase d'action, et les huit libellés qu'elle insère
                // (réglage, type), chacun avec son littéral de repli.
                (
                    "error-designated-account-wrong-type",
                    1,
                    &[
                        ("{ $account }", "{compte}"),
                        ("{ $setting }", "{reglage}"),
                        ("{ $actual }", "{reel}"),
                        ("{ $expected }", "{attendu}"),
                    ],
                ),
                ("error-designated-account-wrong-type-action", 1, &[]),
                // Story tva4b-7 (refs #397, revue de code P1-cible L2) — les trois
                // messages de `VAT_RETURN_NOT_FILED` de la comptabilisation, un par
                // statut, un seul site chacun : `RouteNonDepose::message`. Les tests
                // unitaires tournent sans catalogue : sans cette ligne, aucun ne
                // lirait la clé « remplacé » du catalogue.
                ("error-vat-return-not-filed-settlement", 1, &[]),
                ("error-vat-return-not-filed-settlement-reopened", 1, &[]),
                ("error-vat-return-not-filed-settlement-superseded", 1, &[]),
                // Story 85-8b (AC-2) — le refus de rôle de la TVA due (85-4a) et
                // sa phrase d'action propre, qui parle du rôle et non du type.
                (
                    "error-designated-account-wrong-role",
                    1,
                    &[("{ $account }", "{compte}"), ("{ $setting }", "{reglage}")],
                ),
                ("error-designated-account-wrong-role-action", 1, &[]),
                // Story tva1-2a (#395, AC-9) — les trois refus du taux de TVA
                // hors vigueur, un seul site chacun :
                // `vat_rate_not_valid_at_date_response`.
                (
                    "error-vat-rate-not-valid-at-date",
                    1,
                    &[("{ $date }", "{date}"), ("{ $rates }", "{rates}")],
                ),
                (
                    "error-vat-rate-not-valid-at-invoice-date",
                    1,
                    &[("{ $date }", "{date}"), ("{ $rates }", "{rates}")],
                ),
                (
                    "error-vat-rate-not-valid-today",
                    1,
                    &[("{ $rates }", "{rates}")],
                ),
                ("error-designated-account-setting-receivable", 1, &[]),
                ("error-designated-account-setting-vat-payable", 1, &[]),
                ("error-designated-account-setting-payable", 1, &[]),
                ("error-designated-account-setting-vat-recoverable", 1, &[]),
                ("error-designated-account-type-asset", 1, &[]),
                ("error-designated-account-type-liability", 1, &[]),
                ("error-designated-account-type-revenue", 1, &[]),
                ("error-designated-account-type-expense", 1, &[]),
                // Story 35-1 (#948, D4, D5) — le numéro impossible à produire : la
                // phrase de la pièce, puis celle de la cause, qui nomme le format et
                // l'exercice ; les placeholders cités s'écrivent `{{…}}` en Rust.
                ("error-number-format-unrenderable-invoice", 1, &[]),
                ("error-number-format-unrenderable-credit-note", 1, &[]),
                (
                    "error-number-format-unrenderable-too-long",
                    1,
                    &[
                        ("{ $format }", "{format}"),
                        ("{ $fiscalYear }", "{fiscal_year_name}"),
                        ("{\"{\"}FY{\"}\"}", "{{FY}}"),
                    ],
                ),
                (
                    "error-number-format-unrenderable-brace",
                    1,
                    &[
                        ("{ $format }", "{format}"),
                        ("{ $fiscalYear }", "{fiscal_year_name}"),
                        ("{\"{\"}FY{\"}\"}", "{{FY}}"),
                    ],
                ),
                (
                    "error-number-format-unrenderable-duplicate-invoice",
                    1,
                    &[
                        ("{ $number }", "{numero}"),
                        ("{ $format }", "{format}"),
                        ("{ $fiscalYear }", "{fiscal_year_name}"),
                        ("{\"{\"}SEQ{\"}\"}", "{{SEQ}}"),
                        ("{\"{\"}FY{\"}\"}", "{{FY}}"),
                        ("{\"{\"}YEAR{\"}\"}", "{{YEAR}}"),
                    ],
                ),
                // Story 115-3b (#1609) — la facture émise ailleurs.
                ("error-invoice-external-number-taken", 1, &[]),
                (
                    "error-invoice-external-number-in-sequence",
                    1,
                    &[("{ $number }", "{number}"), ("{ $format }", "{format}")],
                ),
                (
                    "error-invoice-external-vat-mismatch",
                    1,
                    &[("{ $vat }", "{tva}"), ("{ $computed }", "{tva_calculee}")],
                ),
                (
                    "error-invoice-external-total-mismatch",
                    1,
                    &[
                        ("{ $total }", "{total}"),
                        ("{ $computed }", "{total_calcule}"),
                    ],
                ),
                (
                    "error-number-format-unrenderable-duplicate",
                    1,
                    &[
                        ("{ $number }", "{numero}"),
                        ("{ $format }", "{format}"),
                        ("{ $fiscalYear }", "{fiscal_year_name}"),
                        ("{\"{\"}SEQ{\"}\"}", "{{SEQ}}"),
                        ("{\"{\"}FY{\"}\"}", "{{FY}}"),
                        ("{\"{\"}YEAR{\"}\"}", "{{YEAR}}"),
                    ],
                ),
                (
                    "error-number-format-unrenderable-invalid",
                    1,
                    &[("{ $format }", "{format}")],
                ),
                // #1348 (story v0200-corrections-mineures, D1 c) — les vingt et une
                // clés que le serveur appelait sans qu'aucun catalogue les porte (il
                // rendait la clé brute). « Entrée invalide » compte deux sites : le
                // repli de la branche générique et l'`assert_ne!` du module de test
                // (la garde lit le fichier entier) ; le quota porte `{ $max }`.
                ("error-onboarding-reset-forbidden", 1, &[]),
                ("error-invoice-already-paid", 1, &[]),
                ("error-dunning-level-not-found", 1, &[]),
                ("error-reminder-date-in-future", 1, &[]),
                ("error-invoice-not-paused", 1, &[]),
                ("error-dunning-paused", 1, &[]),
                ("error-level-already-sent", 1, &[]),
                ("error-reminder-sent-but-invoice-gone", 1, &[]),
                ("error-reminder-sent-but-not-recorded", 1, &[]),
                ("error-batch-too-large", 1, &[]),
                (
                    "error-batch-exceeds-send-quota",
                    1,
                    &[("{ $max }", "{max}")],
                ),
                ("reconciliation-errors-lock-release-failed", 1, &[]),
                ("reconciliation-errors-fiscal-year-closed", 1, &[]),
                ("reconciliation-errors-transaction-not-pending", 1, &[]),
                ("error-inbox-import-already-running", 1, &[]),
                ("error-import-not-pending-completion", 1, &[]),
                ("error-source-document-not-found", 1, &[]),
                ("error-imported-invoice-not-found", 1, &[]),
                ("error-source-document-gone", 1, &[]),
                ("error-data-length-or-range", 1, &[]),
                ("error-invalid-input-generic", 2, &[]),
                // Story 47-1 (AC-9), reprises par la 47-5 (revue P1 de la 47-1, L9) —
                // les refus du compte miroir : huit raisons, cinq gestes, et la
                // phrase de réactivation au singulier et au pluriel (47-5).
                ("error-mirror-account-self", 1, &[]),
                ("error-mirror-account-unknown", 1, &[]),
                ("error-mirror-account-archived", 1, &[]),
                ("error-mirror-account-account-type", 1, &[]),
                ("error-mirror-account-equity", 1, &[]),
                ("error-mirror-account-not-presentation", 1, &[]),
                // Revue d'intégration P1 de l'Epic 47 (M-1) : un compte de groupe
                // n'est pas miroir, un miroir ne reçoit pas de sous-compte.
                ("error-mirror-account-has-children", 1, &[]),
                (
                    "error-mirror-account-chain",
                    1,
                    &[("{ $number }", "{number}")],
                ),
                ("error-account-is-mirror-archive", 1, SOURCES),
                ("error-account-is-mirror-postable", 1, SOURCES),
                ("error-account-is-mirror-account-type", 1, SOURCES),
                ("error-account-is-mirror-role", 1, SOURCES),
                ("error-account-is-mirror-child", 1, SOURCES),
                ("error-account-is-mirror-reactivate-first", 1, ARCHIVEES),
                (
                    "error-account-is-mirror-reactivate-first-many",
                    1,
                    ARCHIVEES,
                ),
                // Story 80-1a (AC-9, AC-13) — les clés des refus de la fiche de
                // bail (des simples, 7 de raison du compte du loyer), et les deux
                // refus du regroupement d'un compte du loyer (F18).
                // Deux sites : un champ de la fiche, un champ d'une ligne.
                ("error-lease-field-invalid", 2, &[]),
                ("error-lease-end-before-start", 1, &[]),
                ("error-lease-fixed-term-without-end", 1, &[]),
                ("error-lease-rents-empty", 1, &[]),
                ("error-lease-rents-too-many", 1, &[]),
                ("error-lease-first-rent-not-at-start", 1, &[]),
                // Deux sites : la règle de `kesh-core` et la contrainte en base.
                ("error-lease-rent-date-duplicate", 2, &[]),
                ("error-lease-rent-after-end", 1, &[]),
                ("error-lease-amount-invalid", 1, &[]),
                ("error-lease-deposit-inconsistent", 1, &[]),
                ("error-lease-tenant-invalid", 1, &[]),
                ("error-lease-tenant-archived", 1, &[]),
                // Story 116-3 : les personnes du bail.
                ("error-lease-field-missing", 1, &[("{ $field }", "{f}")]),
                ("error-lease-party-role-invalid", 1, &[]),
                ("leases-party-archived", 1, &[]),
                ("leases-party-is-tenant", 1, &[]),
                ("leases-party-too-many", 1, &[]),
                ("leases-party-duplicate", 1, &[]),
                ("leases-party-invalid", 1, &[]),
                // Story 80-1c : les trois refus du code TVA du bail.
                ("error-lease-vat-code-not-found", 1, &[]),
                ("error-lease-vat-code-inactive", 1, &[]),
                ("error-lease-vat-code-sale-expected", 1, &[]),
                ("error-lease-archived", 1, &[]),
                ("error-lease-not-archived", 1, &[]),
                // Story 80-4b : l'objet du bail, ce qui ne se change pas, les charges.
                ("error-lease-charges-regime-not-available", 1, &[]),
                ("error-lease-unit-invalid", 1, &[]),
                ("error-lease-unit-archived", 1, &[]),
                ("error-lease-tenant-immutable", 1, &[]),
                ("error-lease-unit-immutable", 1, &[]),
                (
                    "error-lease-unit-overlap",
                    1,
                    &[
                        ("{ $tenant }", "{tenant}"),
                        ("{ $start }", "{start}"),
                        ("{ $end }", "{end}"),
                    ],
                ),
                (
                    "error-lease-unit-overlap-open",
                    1,
                    &[("{ $tenant }", "{tenant}"), ("{ $start }", "{start}")],
                ),
                // Story 80-5a : le lot des factures de loyer.
                (
                    "error-lease-unit-overlap-archived",
                    1,
                    &[("{ $tenant }", "{tenant}"), ("{ $start }", "{start}")],
                ),
                (
                    "error-lease-month-not-allowed",
                    1,
                    &[("{ $month }", "{demande}"), ("{ $last }", "{last}")],
                ),
                // Story 80-5b : le PDF réuni des loyers d'un mois.
                ("error-lease-batch-pdf-empty", 1, &[]),
                ("error-lease-batch-pdf-too-large", 1, &[]),
                ("error-lease-invoice-field-locked", 1, &[]),
                // Story 80-5a-bis : une périodicité changée hors d'une limite de période.
                (
                    "error-lease-periodicity-not-at-boundary",
                    1,
                    &[("{ $date }", "{date}")],
                ),
                (
                    "error-lease-account-invalid-unknown-or-cross-company",
                    1,
                    &[],
                ),
                ("error-lease-account-invalid-inactive", 1, &[]),
                ("error-lease-account-invalid-not-revenue", 1, &[]),
                ("error-lease-account-invalid-not-postable", 1, &[]),
                ("error-lease-account-invalid-foreign-currency", 1, &[]),
                ("error-lease-account-invalid-fx-difference-account", 1, &[]),
                (
                    "error-lease-account-invalid-fx-difference-account-own",
                    1,
                    &[("{ $number }", "{number}")],
                ),
                // Story 80-4a (AC-16) — les refus des immeubles et des objets.
                ("error-building-field-invalid", 1, &[]),
                ("error-building-unit-field-invalid", 1, &[]),
                ("error-building-name-taken", 1, &[]),
                ("error-building-unit-label-taken", 1, &[]),
                ("error-building-archived", 1, &[]),
                ("error-building-not-archived", 1, &[]),
                ("error-building-unit-archived", 1, &[]),
                ("error-building-unit-not-archived", 1, &[]),
                ("error-building-in-use", 1, &[]),
                ("error-building-unit-in-use", 1, &[]),
                (
                    "error-account-parent-designated-lease",
                    1,
                    &[
                        ("{ $number }", "{parent_number}"),
                        ("{ $lease }", "{object_label}"),
                        ("{ $tenant }", "{tenant_name}"),
                    ],
                ),
                (
                    "error-account-reactivate-parent-designated-lease",
                    1,
                    &[
                        ("{ $child }", "{child}"),
                        ("{ $number }", "{parent_number}"),
                        ("{ $lease }", "{object_label}"),
                        ("{ $tenant }", "{tenant_name}"),
                    ],
                ),
                // Les deux énumérations qui reçoivent le bail (F18).
                ("error-account-currency-in-use", 1, &[]),
                (
                    "error-fx-account-revenue-account",
                    1,
                    &[("{ $subject }", "{subject}")],
                ),
            ],
        ),
        (
            "crates/kesh-api/src/routes/fiscal_years.rs",
            &[("error-fiscal-year-reopen-blocked", 1, &[])],
        ),
        (
            "crates/kesh-api/src/routes/opening_balances.rs",
            &[("error-opening-balances-first-year-closed", 2, &[])],
        ),
        // Story 32-1d (#711, L-B7) — le refus du réglage de sauvegarde hors
        // domaine.
        (
            "crates/kesh-api/src/routes/backup_schedule.rs",
            &[("admin-backup-schedule-error-out-of-domain", 1, &[])],
        ),
        // Story v0172-session (0.17.3, CR #891) — le refus d'une durée
        // d'inactivité hors bornes.
        (
            "crates/kesh-api/src/routes/session_settings.rs",
            &[
                ("admin-session-settings-error-out-of-domain", 1, &[]),
                // Story 2067a — le refus d'une durée « rester connecté » hors bornes.
                (
                    "admin-session-settings-error-remember-days-out-of-domain",
                    1,
                    &[],
                ),
            ],
        ),
        // Story 32-5c (refs #723, AC-c3) — les refus de la gestion des clés MCP.
        (
            "crates/kesh-api/src/routes/mcp_keys.rs",
            &[
                ("admin-mcp-keys-error-name-required", 1, &[]),
                ("admin-mcp-keys-error-name-too-long", 1, &[]),
                ("admin-mcp-keys-error-scopes-empty", 1, &[]),
                ("admin-mcp-keys-error-scope-unknown", 1, PORTEE),
                ("admin-mcp-keys-error-expiry-past", 1, &[]),
                // Revue de code P1 de la 32-5c (E1 = B9) — l'an 9999 de `DATETIME`.
                ("admin-mcp-keys-error-expiry-out-of-range", 1, &[]),
                ("admin-mcp-keys-error-send-validation-unknown", 1, &[]),
                ("admin-mcp-keys-error-version-invalid", 1, &[]),
            ],
        ),
        // Story 32-5c (refs #723, AC-c4) — les refus des réglages du serveur MCP.
        (
            "crates/kesh-api/src/routes/mcp_server_settings.rs",
            &[
                ("admin-mcp-settings-error-too-many-entries", 1, &[]),
                ("admin-mcp-settings-error-entry-too-long", 1, &[]),
                ("admin-mcp-settings-error-network-invalid", 1, ENTREE),
                (
                    "admin-mcp-settings-error-network-host-bits",
                    1,
                    ENTREE_ATTENDU,
                ),
                ("admin-mcp-settings-error-origin-invalid", 1, ENTREE),
            ],
        ),
        // Story 35-2a (#955, #964, AC8) — le refus du PDF : 39 clés neuves (une par
        // champ et par raison, les replis par raison, les causes sans champ, l'avoir)
        // et trois reprises, toutes rendues par `refus_pdf`.
        (
            "crates/kesh-api/src/routes/invoice_pdf_service.rs",
            &[
                ("invoice-pdf-error-charset-company-name", 1, CARACTERE),
                ("invoice-pdf-error-charset-company-street", 1, CARACTERE),
                ("invoice-pdf-error-charset-company-building", 1, CARACTERE),
                (
                    "invoice-pdf-error-charset-company-postal-code",
                    1,
                    CARACTERE,
                ),
                ("invoice-pdf-error-charset-company-city", 1, CARACTERE),
                ("invoice-pdf-error-charset-client-name", 1, CARACTERE),
                ("invoice-pdf-error-charset-client-street", 1, CARACTERE),
                ("invoice-pdf-error-charset-client-building", 1, CARACTERE),
                ("invoice-pdf-error-charset-client-postal-code", 1, CARACTERE),
                ("invoice-pdf-error-charset-client-city", 1, CARACTERE),
                ("invoice-pdf-error-charset-invoice-number", 1, CARACTERE),
                ("invoice-pdf-error-charset-other", 1, CARACTERE),
                ("invoice-pdf-error-empty-company-name", 1, &[]),
                ("invoice-pdf-error-empty-company-postal-code", 1, &[]),
                ("invoice-pdf-error-empty-company-city", 1, &[]),
                ("invoice-pdf-error-empty-client-name", 1, &[]),
                ("invoice-pdf-error-empty-client-postal-code", 1, &[]),
                ("invoice-pdf-error-empty-client-city", 1, &[]),
                ("invoice-pdf-error-empty-other", 1, &[]),
                ("invoice-pdf-error-too-long-company-name", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-company-street", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-company-building", 1, LONGUEUR),
                (
                    "invoice-pdf-error-too-long-company-postal-code",
                    1,
                    LONGUEUR,
                ),
                ("invoice-pdf-error-too-long-company-city", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-client-name", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-client-street", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-client-building", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-client-postal-code", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-client-city", 1, LONGUEUR),
                ("invoice-pdf-error-too-long-other", 1, LONGUEUR),
                ("invoice-pdf-error-iban-invalid", 1, &[]),
                ("invoice-pdf-error-qr-iban-invalid", 1, &[]),
                ("invoice-pdf-error-iban-foreign", 1, PAYS_IBAN),
                ("invoice-pdf-error-iban-is-qr-iban", 1, &[]),
                ("invoice-pdf-error-internal", 1, &[]),
                ("invoice-pdf-error-amount-invalid", 1, &[]),
                ("invoice-pdf-error-currency-invalid", 1, &[]),
                ("invoice-pdf-error-country-invalid", 1, PAYS),
                ("invoice-pdf-error-country-invalid-company", 1, PAYS),
                ("invoice-pdf-error-country-invalid-client", 1, PAYS),
                ("credit-note-pdf-error-contact-missing", 1, &[]),
                ("invoice-pdf-error-contact-missing", 1, &[]),
                ("invoice-pdf-error-no-primary-bank", 1, &[]),
                ("invoice-pdf-error-client-address-required", 1, &[]),
            ],
        ),
    ];
    let continuation = Regex::new(r"\\\n\s*").unwrap();
    let fr = catalogue_fr();
    // Revue de code P1 de la 27-2 (E-4) : une variable Fluent renommée dans une
    // seule locale laisserait l'utilisateur de cette langue sans la valeur —
    // chaque paramètre se contrôle donc dans les QUATRE catalogues.
    let autres: Vec<(&str, HashMap<String, String>)> = ["de-CH", "en-CH", "it-CH"]
        .into_iter()
        .map(|l| (l, catalogue(l)))
        .collect();
    for (fichier, cles) in TABLE {
        let source = continuation.replace_all(&lire(fichier), "").into_owned();
        for (cle, sites, parametres) in cles {
            let mut valeur = fr
                .get(*cle)
                .unwrap_or_else(|| panic!("fr-CH : {cle} absente"))
                .clone();
            for (fluent, rust) in *parametres {
                assert!(valeur.contains(fluent), "fr-CH : {cle} sans {fluent}");
                for (locale, cat) in &autres {
                    let v = cat
                        .get(*cle)
                        .unwrap_or_else(|| panic!("{locale} : {cle} absente"));
                    assert!(v.contains(fluent), "{locale} : {cle} sans {fluent}");
                }
                valeur = valeur.replace(fluent, rust);
            }
            let litteral = format!("\"{valeur}\"");
            assert_eq!(
                source.matches(&litteral).count(),
                *sites,
                "{fichier} : repli de {cle} différent du catalogue ({valeur})"
            );
        }
        for perime in [
            "rouvrir l'exercice pour",
            "rouvrez-le",
            "dans les réglages :",
        ] {
            assert!(!source.contains(perime), "{fichier} : « {perime} »");
        }
    }
    // Story tva1-4b (revue de code P1, L-3) — les onze refus de fond d'une
    // ligne codée. Leur repli se compose d'un préfixe commun (`line_message`,
    // ou le `format!` des refus de groupe) et d'une suite littérale par clé :
    // la table ci-dessus, qui cherche le repli entier, ne les verrait pas. Le
    // préfixe du catalogue doit être celui du code, la suite y figurer une fois,
    // et les quatre locales porter les variables du préfixe.
    let ligne = ("Ligne { $line } : ", "\"Ligne {line} : {suite}\"");
    let groupe = (
        "Groupe { $group }, ligne { $line } : ",
        "\"Groupe {group}, ligne {line} : {suite}\"",
    );
    let erreurs = continuation
        .replace_all(&lire("crates/kesh-api/src/errors.rs"), "")
        .into_owned();
    for (_, gabarit) in [ligne, groupe] {
        assert!(
            erreurs.contains(gabarit),
            "errors.rs : gabarit de repli {gabarit} absent"
        );
    }
    for (cle, (prefixe, _)) in [
        ("error-vat-line-code-not-found", ligne),
        ("error-vat-line-code-inactive", ligne),
        ("error-vat-line-not-registered", ligne),
        ("error-vat-line-year-not-set", ligne),
        ("error-vat-line-code-not-valid-for-method", ligne),
        ("error-vat-line-tax-line-not-allowed", ligne),
        ("error-vat-line-tax-line-not-on-vat-account", ligne),
        ("error-vat-line-base-line-on-vat-account", ligne),
        ("error-vat-line-sale-code-on-expense-debit", ligne),
        ("error-vat-line-group-mixed-codes", groupe),
        ("error-vat-line-tax-line-without-base", groupe),
    ] {
        let valeur = fr
            .get(cle)
            .unwrap_or_else(|| panic!("fr-CH : {cle} absente"));
        let suite = valeur
            .strip_prefix(prefixe)
            .unwrap_or_else(|| panic!("fr-CH : {cle} ne commence pas par « {prefixe} »"));
        assert!(
            !suite.contains("{ $"),
            "fr-CH : {cle}, variable hors préfixe"
        );
        assert_eq!(
            erreurs.matches(&format!("\"{suite}\"")).count(),
            1,
            "errors.rs : repli de {cle} différent du catalogue ({suite})"
        );
        // La suite est celle du bras de CETTE clé (revue de code P2, L4) :
        // la clé et sa suite se suivent, aux espaces près. Deux replis
        // permutés passeraient le contrôle précédent.
        let liee = Regex::new(&format!(
            "\"{}\",\\s*\"{}\"",
            regex::escape(cle),
            regex::escape(suite)
        ))
        .unwrap();
        assert!(
            liee.is_match(&erreurs),
            "errors.rs : la clé {cle} n'est pas suivie de sa suite ({suite})"
        );
        for (locale, cat) in &autres {
            let v = cat
                .get(cle)
                .unwrap_or_else(|| panic!("{locale} : {cle} absente"));
            for var in ["{ $line }", "{ $group }"] {
                assert_eq!(
                    v.contains(var),
                    prefixe.contains(var),
                    "{locale} : {cle} et {var}"
                );
            }
        }
    }
}

/// Les sources Rust de `crates/kesh-api/src`, chemin relatif à la racine et texte.
fn sources_kesh_api() -> Vec<(String, String)> {
    let racine_txt = racine().to_string_lossy().into_owned();
    let mut out: Vec<(String, String)> =
        fichiers_sous("crates/kesh-api/src", &|n| n.ends_with(".rs"))
            .into_iter()
            .map(|p| {
                let texte = std::fs::read_to_string(&p).unwrap();
                let rel = p.to_string_lossy().replace(&racine_txt, "");
                (rel.trim_start_matches('/').to_string(), texte)
            })
            .collect();
    out.sort();
    assert!(out.len() > 50, "sources de kesh-api lues à vide");
    out
}

/// Retire d'un source Rust les modules `#[cfg(test)] mod … { … }`, accolades
/// appariées. Les accolades des chaînes (`"…"`, `r"…"`, `r#"…"#`), des caractères
/// (`'{'`) et des commentaires (`//`, `/* */`) ne comptent pas : un doc-comment
/// `{ $count }` ne doit pas fermer le module avant son terme.
fn sans_modules_de_test(source: &str) -> String {
    let ouverture = Regex::new(
        r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{",
    )
    .unwrap();
    let mut out = String::new();
    let mut reste = source;
    while let Some(m) = ouverture.find(reste) {
        out.push_str(&reste[..m.start()]);
        let corps = &reste[m.end()..];
        let fin = fin_du_bloc(corps)
            .unwrap_or_else(|| panic!("module de test non fermé : {}", &reste[m.start()..m.end()]));
        reste = &corps[fin..];
    }
    out.push_str(reste);
    out
}

/// Un `r` en position `i` peut ouvrir une chaîne brute (`r"…"`, `r#"…"#`, `br"…"`,
/// `br#"…"#`) : le caractère qui précède n'est pas un identifiant, **ou** c'est un `b`
/// lui-même non précédé d'un identifiant (#1099 : `br"…"` était lu comme une chaîne
/// échappée, et son `\"` final ne la fermait pas).
fn debut_de_brute_possible(b: &[u8], i: usize) -> bool {
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    i == 0 || !ident(b[i - 1]) || (b[i - 1] == b'b' && (i == 1 || !ident(b[i - 2])))
}

/// Position, dans `corps` (qui suit une `{` ouvrante), juste après l'accolade qui
/// la ferme ; `None` si elle manque.
fn fin_du_bloc(corps: &str) -> Option<usize> {
    let b = corps.as_bytes();
    let mut i = 0;
    let mut profondeur = 1usize;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i += 1;
            }
            b'r' if (b.get(i + 1) == Some(&b'"') || b.get(i + 1) == Some(&b'#'))
                && debut_de_brute_possible(b, i) =>
            {
                let mut j = i + 1;
                let mut dieses = 0;
                while b.get(j) == Some(&b'#') {
                    dieses += 1;
                    j += 1;
                }
                if b.get(j) == Some(&b'"') {
                    let fermeture: Vec<u8> = std::iter::once(b'"')
                        .chain(std::iter::repeat_n(b'#', dieses))
                        .collect();
                    j += 1;
                    while j < b.len() && !b[j..].starts_with(&fermeture) {
                        j += 1;
                    }
                    i = j + fermeture.len() - 1;
                }
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                // Un caractère (`'{'`, `'\''`, `'\u{2013}'`) ; sinon une durée de vie.
                // Caractère échappé : sauter `'`, `\` et l'octet échappé avant de chercher la
                // quote fermante (Story 36-15, revue P1, B1-1 : `'\''` s'arrêtait sur la quote
                // échappée).
                if b.get(i + 1) == Some(&b'\\') {
                    i += 3;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                } else if let Some(c) = corps[i + 1..].chars().next()
                    && corps[i + 1 + c.len_utf8()..].starts_with('\'')
                {
                    i += c.len_utf8() + 1;
                }
            }
            b'{' => profondeur += 1,
            b'}' => {
                profondeur -= 1;
                if profondeur == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Anti-test-muet de [`sans_modules_de_test`] : le module est retiré entier, même
/// quand ses chaînes, caractères et commentaires portent des accolades ; le code
/// qui le suit reste.
#[test]
fn sans_modules_de_test_apparie_les_accolades() {
    let source = "fn a() { X(1) }\n#[cfg(test)]\nmod tests {\n    // { ouverte\n    \
                  fn t() { let _ = \"}\"; let _ = '{'; let _ = r#\"}\"#; X(2); }\n    \
                  /* } */\n}\nfn b<'a>(_: &'a str) { X(3) }\n";
    let reste = sans_modules_de_test(source);
    assert!(reste.contains("X(1)") && reste.contains("X(3)"), "{reste}");
    assert!(!reste.contains("X(2)"), "{reste}");
    // Story 36-15, revue P1 (B1-1) : un `'\''` suivi d'un caractère `'{'` ne doit pas
    // faire compter l'accolade du second.
    let echappe = "#[cfg(test)]\nmod tests {\n    fn t() { let _ = ['\\'','{']; X(2); }\n}\nfn b() { X(3) }\n";
    let reste = sans_modules_de_test(echappe);
    assert!(reste.contains("X(3)") && !reste.contains("X(2)"), "{reste}");
}

/// **Story 35-2a, AC13** (D10) — l'état i18n global des messages d'erreur ne
/// s'initialise qu'au démarrage. `errors::t` rend le repli tant que
/// `init_error_i18n` n'a pas été appelée : un test de `src/` qui l'appellerait
/// changerait, pour tout le processus de `cargo test`, ce que lisent les autres —
/// vert sous nextest (un processus par test), rouge en CI. Le nom ne s'écrit donc
/// qu'à **deux** endroits, `mod tests` et commentaires compris : la définition
/// d'`errors.rs` et l'appel de `main.rs`. Un alias (`use … as …`) l'écrit aussi.
#[test]
fn l_etat_i18n_global_ne_s_initialise_qu_au_demarrage() {
    let mut sites: Vec<String> = Vec::new();
    for (fichier, texte) in sources_kesh_api() {
        for (n, ligne) in texte.lines().enumerate() {
            for _ in ligne.matches("init_error_i18n") {
                sites.push(format!("{fichier}:{} {}", n + 1, ligne.trim()));
            }
        }
    }
    assert_eq!(
        sites.len(),
        2,
        "init_error_i18n hors de ses deux sites : {sites:#?}"
    );
    assert!(
        sites[0].starts_with("crates/kesh-api/src/errors.rs:")
            && sites[0].contains("pub fn init_error_i18n("),
        "{sites:#?}"
    );
    assert!(
        sites[1].starts_with("crates/kesh-api/src/main.rs:"),
        "{sites:#?}"
    );
}

/// Les sites où s'écrit le **nom** `InvoiceNotPdfReady` dans des sources de
/// `kesh-api/src` : mot entier (la construction `AppError::InvoiceNotPdfReady(…)`, un
/// `.map_err(AppError::InvoiceNotPdfReady)` et un `use … as …` s'y comptent tous),
/// hors `errors.rs`, hors modules de test, **lignes de commentaire écartées** (premier
/// contenu `//`, donc `///` et `//!`).
///
/// **Angle mort assumé** (cas rare, sans effet sur les comptes) : un commentaire en fin
/// de ligne de code (`x(); // InvoiceNotPdfReady`) compte.
fn sites_du_refus_pdf(sources: &[(String, String)]) -> Vec<String> {
    let nom = Regex::new(r"\bInvoiceNotPdfReady\b").unwrap();
    let mut sites: Vec<String> = Vec::new();
    for (fichier, texte) in sources {
        if fichier.ends_with("/errors.rs") {
            continue;
        }
        for (n, ligne) in sans_modules_de_test(texte).lines().enumerate() {
            if ligne.trim_start().starts_with("//") {
                continue;
            }
            for _ in nom.find_iter(ligne) {
                sites.push(format!("{fichier}:{} {}", n + 1, ligne.trim()));
            }
        }
    }
    sites
}

/// **Story 35-2a, AC14** (D3) ; **94-5, #1099** — le refus `INVOICE_NOT_PDF_READY` ne
/// se construit qu'à un endroit, la fonction `refus` d'`invoice_pdf_service.rs`, qui le
/// rend localisé ; l'autre occurrence est le motif de `classify_render_error`
/// (`invoice_email.rs`). On compte le **nom** (voir [`sites_du_refus_pdf`]), non le
/// motif d'appel : un alias ou un `.map_err(AppError::InvoiceNotPdfReady)` ne lui
/// échappe plus.
#[test]
fn le_refus_du_pdf_ne_se_construit_qu_a_un_endroit() {
    let sites = sites_du_refus_pdf(&sources_kesh_api());
    assert_eq!(
        sites.len(),
        2,
        "InvoiceNotPdfReady hors de ses deux sites : {sites:#?}"
    );
    assert!(
        sites
            .iter()
            .any(|s| s.starts_with("crates/kesh-api/src/routes/invoice_email.rs:")),
        "{sites:#?}"
    );
    assert!(
        sites
            .iter()
            .any(|s| s.starts_with("crates/kesh-api/src/routes/invoice_pdf_service.rs:")),
        "{sites:#?}"
    );
}

/// Sondes de [`sites_du_refus_pdf`] (#1099) : ce que la garde annonce rougit.
#[test]
fn sites_du_refus_pdf_voit_le_nom_sous_toutes_ses_formes() {
    let src = |texte: &str| {
        vec![(
            "crates/kesh-api/src/routes/x.rs".to_string(),
            texte.to_string(),
        )]
    };
    // La forme d'appel, la forme passée en fonction et l'alias : trois sites.
    assert_eq!(
        sites_du_refus_pdf(&src("fn f() { AppError::InvoiceNotPdfReady(m) }")).len(),
        1
    );
    assert_eq!(
        sites_du_refus_pdf(&src("fn f() { r.map_err(AppError::InvoiceNotPdfReady) }")).len(),
        1,
        "`.map_err(AppError::InvoiceNotPdfReady)` doit compter"
    );
    assert_eq!(
        sites_du_refus_pdf(&src(
            "use crate::errors::AppError::InvoiceNotPdfReady as P;\n"
        ))
        .len(),
        1,
        "un alias doit compter"
    );
    // Mot entier seulement.
    assert_eq!(
        sites_du_refus_pdf(&src("fn f() { InvoiceNotPdfReadyX }")).len(),
        0
    );
    // Un commentaire (`//`, `///`, `//!`) ne compte pas ; ni un module de test.
    for commentaire in [
        "/// InvoiceNotPdfReady",
        "    // InvoiceNotPdfReady",
        "//! InvoiceNotPdfReady",
    ] {
        assert_eq!(
            sites_du_refus_pdf(&src(commentaire)).len(),
            0,
            "{commentaire}"
        );
    }
    assert_eq!(
        sites_du_refus_pdf(&src(
            "#[cfg(test)]\nmod tests { fn t() { InvoiceNotPdfReady(1) } }\n"
        ))
        .len(),
        0
    );
    // Angle mort écrit : un commentaire en fin de ligne de code compte.
    assert_eq!(
        sites_du_refus_pdf(&src("x(); // InvoiceNotPdfReady")).len(),
        1
    );
}

/// #1099 — `fin_du_bloc` lit `br"…"` / `br#"…"#` comme une chaîne brute : l'antislash
/// final ne l'échappe pas et l'accolade qui suit n'est pas fermée à tort.
#[test]
fn fin_du_bloc_lit_les_chaines_brutes_d_octets() {
    let source = "#[cfg(test)]\nmod tests {\n    fn t() { let _ = br\"\\\"; let _ = br#\"}\"#; X(2); }\n}\nfn b() { X(3) }\n";
    let reste = sans_modules_de_test(source);
    assert!(reste.contains("X(3)") && !reste.contains("X(2)"), "{reste}");
    // Un identifiant qui finit par `b` n'ouvre pas une chaîne brute (`ab` + `r"`…) : inchangé.
    assert!(!debut_de_brute_possible(b"abr\"x\"", 2));
    assert!(debut_de_brute_possible(b"(br\"x\"", 2));
    assert!(debut_de_brute_possible(b"br\"x\"", 1));
}

/// **G12** (#569) — le manuel utilisateur et le guide d'API disent l'ordre de
/// réouverture (« en commençant par le plus récent »).
#[test]
fn le_manuel_dit_l_ordre_de_reouverture() {
    const MARQUEUR: &str = "en commençant par le plus récent";
    let manuel = normaliser(&lire("docs/manual/fr/user-manual.tex"));
    for interdit in ["doit d'abord le rouvrir", "doit d'abord rouvrir l'exercice"] {
        assert!(
            !manuel.contains(interdit),
            "user-manual.tex : « {interdit} »"
        );
    }
    let n = manuel.matches(MARQUEUR).count();
    assert!(
        n >= 7,
        "user-manual.tex : marqueur d'ordre {n} fois, 7 attendues au moins"
    );

    let api = normaliser(&lire("docs/api-external.md"));
    assert!(
        !api.contains("doit le rouvrir"),
        "api-external.md : « doit le rouvrir »"
    );
    assert!(
        api.contains(MARQUEUR),
        "api-external.md : marqueur d'ordre absent"
    );
}

/// Les pages françaises du site public (#1943), lues par G18 et G25.
const SITE_FRANCAIS: [&str; 6] = [
    "website/404.html",
    "website/about.html",
    "website/index.html",
    "website/installer.html",
    "website/issues.html",
    "website/roadmap.html",
];

/// Les textes anglais pour les utilisateurs (#1943), lus par G18 et G25 : la brochure, la
/// fiche technique et les cinq pages anglaises du site.
const TEXTES_ANGLAIS: [&str; 7] = [
    "docs/manual/en/marketing-brochure.tex",
    "docs/manual/en/datasheet.tex",
    "website/en/about.html",
    "website/en/index.html",
    "website/en/install.html",
    "website/en/issues.html",
    "website/en/roadmap.html",
];

/// **#1943** — [`SITE_FRANCAIS`] et [`TEXTES_ANGLAIS`] nomment toutes les pages du site et tous
/// les documents anglais, au premier niveau des trois dossiers : une page neuve rougit ici, au
/// lieu d'échapper à G18 et à G25. Un sous-dossier n'est pas lu.
#[test]
fn le_site_et_les_textes_anglais_sont_tous_lus() {
    let presents = |dossier: &str, extension: &str| {
        let mut v: Vec<String> = std::fs::read_dir(racine().join(dossier))
            .unwrap_or_else(|e| panic!("{dossier} illisible : {e}"))
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.ends_with(extension))
            .map(|n| format!("{dossier}/{n}"))
            .collect();
        v.sort();
        v
    };
    assert_eq!(presents("website", ".html"), SITE_FRANCAIS);
    let mut anglais = presents("docs/manual/en", ".tex");
    anglais.extend(presents("website/en", ".html"));
    let mut lus = TEXTES_ANGLAIS;
    lus.sort_unstable();
    anglais.sort();
    assert_eq!(anglais, lus);
}

/// Le texte d'une page du site, pour G18 : les balises de mise en forme et les espaces
/// insécables écrites en entité cèdent la place à une espace, sans quoi « another
/// <strong>company</strong> » échappe aux motifs. Angles morts : les attributs des
/// balises retirées, les balises absentes de la liste, les autres entités.
fn texte_de_page(html: &str) -> String {
    Regex::new(r"</?(?:a|abbr|b|br|code|em|i|small|span|strong)\b[^>]*>|&nbsp;|&#160;")
        .unwrap()
        .replace_all(html, " ")
        .into_owned()
}

/// Un document, sans ses commentaires LaTeX. Le site n'en a pas : `%` y est du texte.
fn lire_document(chemin: &str) -> String {
    let brut = lire(chemin);
    if chemin.ends_with(".tex") {
        manuel::sans_commentaires(&brut)
    } else {
        brut
    }
}

/// Story 87-7a (AC-3, AC-9 ; L-1) — `api-external.md` documente le refus à confirmer
/// d'une contre-passation de transition, et ne cite plus le code de la garde retirée.
#[test]
fn l_api_dit_la_contre_passation_d_une_transition() {
    let api = lire("docs/api-external.md");
    assert!(api.contains("VAT_TRANSITION_ENTRY_SETTLED"));
    assert!(api.contains("acknowledgeSettledTransition"));
    assert!(!api.contains("VAT_TRANSITION_REVERSED_FOR_PIECE"));
}

/// Story 87-7b1 (AC-7 ; L-1) — une facture déjà transitionnée est reprise : ni l'API
/// ni le manuel ne parlent plus du signalement retiré ; tous deux disent la reprise.
#[test]
fn la_reprise_d_une_facture_transitionnee_remplace_le_signalement() {
    let api = lire("docs/api-external.md");
    let manuel = lire("docs/manual/fr/chapitres/utilisateur/tva.tex");
    for retire in ["redeferral", "toReverse"] {
        assert!(!api.contains(retire), "api-external.md : « {retire} »");
    }
    for retire in [
        "Les factures à faire vérifier",
        "ne re-diffère",
        "re-différée",
    ] {
        assert!(!manuel.contains(retire), "manuel : « {retire} »");
    }
    assert!(manuel.contains(
        "Une facture passée par plusieurs changements de mode est reprise à chaque transition, pour la part encore due."
    ));
    assert!(
        api.contains("une facture passée par plusieurs changements de mode est reprise à chaque")
    );
}

/// Le domaine de G18 : la documentation utilisateur (manuels français, README,
/// guide de démarrage, site et textes anglais) — la première part de l'inventaire de l'AC 3 de la
/// 15-14b. Les catalogues et le code (noms de table, de route, commentaires)
/// sont assumés en bloc à la fiche.
fn documentation_utilisateur() -> Vec<(String, String)> {
    let mut docs: Vec<(String, String)> = manuels_fr()
        .into_iter()
        .map(|(nom, texte)| (nom.to_string(), texte))
        .collect();
    docs.push(("README.md".into(), lire("README.md")));
    for chemin in fichiers_sous("docs/user-guide/fr", &|n: &str| n.ends_with(".md")) {
        let relatif = chemin
            .strip_prefix(racine())
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let texte = std::fs::read_to_string(&chemin).unwrap();
        docs.push((relatif, texte));
    }
    for chemin in SITE_FRANCAIS.iter().chain(&TEXTES_ANGLAIS) {
        let texte = lire_document(chemin);
        assert!(texte.len() > 1000, "G18 — {chemin} lu à vide");
        docs.push((chemin.to_string(), texte));
    }
    assert!(
        docs.len() >= 5,
        "documentation utilisateur lue à vide : {}",
        docs.len()
    );
    docs
}

/// Les formes qui promettent plusieurs sociétés par installation (motif de
/// l'inventaire de l'AC 3, une alternative par entrée). Le crate `regex` n'a
/// pas de lookahead : chaque alternative est cherchée **séparément**, ce qui
/// compte les occurrences qui se recouvrent (`plusieurs companies` et
/// `companies`) comme la commande `perl` d'inventaire (C-15-14-27).
/// « compte dédié » n'y entre que dans ses locutions `ou` / `via` : l'expression
/// nue est d'usage courant (« un compte dédié aux frais »). Élargi en revue de
/// code P1 (E-2, A-6) aux tournures plurielles et au titre « Multi-sociétés ».
const MULTI_SOCIETE: &[&str] = &[
    r"(?i)toutes? (?:les )?(?:sociétés|entreprises|companies)",
    r"(?i)ensemble des sociétés",
    r"(?i)entre (?:plusieurs )?(?:sociétés|dossiers)",
    r"(?i)(?:autre|seconde|deuxième) société",
    // #2044 : « deux sociétés » promet autant qu'« une autre société ».
    r"(?i)deux (?:sociétés|entreprises)",
    r"(?i)multi-soci\w*",
    // Revue de code P2 (E2-6) : formes équivalentes, aucun site au 2026-10-09.
    r"(?i)plusieurs (?:entreprises|mandants)",
    r"(?i)multi-?entreprises?",
    // #1943 : les formes anglaises, avec `\bcompanies\b` plus bas ([`TEXTES_ANGLAIS`]).
    // Aucun site au 2026-12-27. Angle mort : une promesse tournée autrement.
    r"(?i)multi[- ]?compan(?:y|ies)",
    r"(?i)\b(?:another|other|second|several|multiple|two) compan(?:y|ies)\b",
    r"(?i)vos sociétés",
    r"(?i)plusieurs (?:sociétés|companies)",
    r"(?i)\bcompanies\b",
    r"(?i)(?:ou|via) un compte dédié",
    r"(?i)nouvelle company",
    r"(?i)super.?admin",
    r"(?i)kesh-cli",
    r"(?i)même instance",
    r"(?i)sélecteur (?:de société|multi-dossiers|permettant de basculer)",
];

/// Les occurrences **assumées** de [`MULTI_SOCIETE`] : liste fermée, un
/// fragment normalisé par site, chacun trouvé une et une seule fois.
const MULTI_SOCIETE_ASSUME: &[(&str, &str)] = &[
    // Dit l'absence (deux occurrences : `super-admin`, `sélecteur de société`).
    (
        "docs/manual/fr/admin-manual.tex",
        "il n'existe pas de rôle « super-admin » cross-société ni de sélecteur de société",
    ),
    // #2044 : deux contacts ou deux lignes à lettrer, de deux
    // sociétés d'un même groupe, non une promesse de plusieurs sociétés dans Kesh
    // (deux phrases, deux fragments distincts).
    (
        "docs/manual/fr/user-manual.tex",
        "deux sociétés d'un même groupe, deux factures du même montant",
    ),
    (
        "docs/manual/fr/user-manual.tex",
        "deux sociétés d'un même groupe, deux homonymes",
    ),
    // La proposition de fournisseur d'un paiement : deux contacts du même groupe, tous deux
    // proposés.
    (
        "docs/manual/fr/user-manual.tex",
        "deux sociétés d'un même groupe aux noms presque identiques",
    ),
    // Nom de table.
    ("README.md", "FK vers `companies.id`"),
    // Nom de table : la clé étrangère recréée par le remède de moteur (Story
    // 28-3, #633, § « Exporter (sauvegarde complète) »).
    (
        "docs/manual/fr/admin-manual.tex",
        "REFERENCES companies(id) ON DELETE CASCADE",
    ),
    // Ajoutés en revue de code P1 (motif élargi) — absence ou modèle, vrais
    // pour une installation à une société.
    // L'absence, deux phrases distinctes (public visé ; configuration).
    (
        "docs/manual/fr/admin-manual.tex",
        "Un dossier = une instance : l'interface ne crée pas de seconde société",
    ),
    (
        "docs/manual/fr/admin-manual.tex",
        "L'interface ne crée pas de seconde société et ne permet pas d'en changer",
    ),
    // L'absence (chapitre « Configuration », section « Une installation, une société »).
    (
        "docs/manual/fr/admin-manual.tex",
        "Aucun écran ne rattache un compte à une autre société",
    ),
    // Story 32-6c (§ « Diagnostiquer le filtre d'adresse du serveur MCP ») :
    // ce que le journal écrit pour une installation qui porte plus d'une
    // société — le cas existe (réglages MCP par société, installations
    // touchées par #528/#542), la phrase décrit le journal et ne promet pas
    // qu'on puisse en créer une seconde.
    (
        "docs/manual/fr/admin-manual.tex",
        "Avec plusieurs sociétés activées, chaque requête écrit",
    ),
    // Story 32-7 (§ « Le serveur MCP », fiche AC-18 (4) et (5)) : ce que voit la
    // clé d'une société quand une AUTRE société servie admet l'adresse ou
    // l'origine — le cas existe (réglages MCP par société, installations
    // touchées par #528/#542) ; les phrases décrivent le refus et ne promettent
    // pas qu'on puisse créer une seconde société.
    (
        "docs/manual/fr/admin-manual.tex",
        "Sur une installation à plusieurs sociétés, la clé d'une société ainsi coupée",
    ),
    (
        "docs/manual/fr/admin-manual.tex",
        "quand elle vient d'une adresse qu'une autre société servie admet",
    ),
    (
        "docs/manual/fr/admin-manual.tex",
        "admise par une autre société servie --- reçoit le 401",
    ),
    // Story 76-4 (#709, § « Test de restauration périodique ») : le NOM DE
    // TABLE `companies`, dans la commande du repli et dans la phrase qui la
    // précède ; il ne promet aucune seconde société.
    (
        "docs/manual/fr/admin-manual.tex",
        "la sauvegarde des tables (accounts, companies)",
    ),
    (
        "docs/manual/fr/admin-manual.tex",
        "then \"companies\" else . end",
    ),
];

/// Nombre **exact** d'occurrences de [`MULTI_SOCIETE`] dans la documentation
/// utilisateur, toutes assumées (recompté le 2026-10-09 en revue de code P1 :
/// 7 de la forme d'origine + 9 du motif élargi ; + 1 le 2026-10-13, Story 28-3 :
/// le nom de table du remède de moteur ; + 1 le 2026-10-26, Story 32-6c : le
/// journal du filtre d'adresse ; + 3 le 2026-10-27, Story 32-7 : le second volet
/// de P7-H3 et le 401 d'une origine admise par une autre société, § « Le serveur
/// MCP » ; + 1 le 2026-11-07, Story 33-5 : le chemin de la route de l'adresse ;
/// puis + 1 le 2026-11-16, Story 37-1 : le chemin de la route du réglage multi-devises,
/// au manuel utilisateur ; + 2 le 2026-12-02, Story 76-4 : le nom de table
/// `companies` de la commande du repli du test de restauration, au manuel
/// d'administration ; − 6 le 2026-12-05, Story 77-32a : la brochure ne parle plus
/// de multi-société, ses boîtes « Fiduciaires » et « Fiduciaire » étant retirées,
/// soit 25 − 6 = 19 ; − 3 le 2026-12-08, Story 77-14 : le chapitre « Isolation des
/// données par société » du manuel utilisateur est fondu dans « Bienvenue dans
/// Kesh », soit 19 − 3 = 16 ; − 1 le 2026-12-09, Story 77-18 : le chapitre « Configuration »
/// du manuel d'administration ne décrit plus le modèle de données comme multi-société,
/// soit 16 − 1 = 15 ; + 3 le 2026-12-21, #2044 : le motif « deux sociétés » voit les
/// trois phrases « deux sociétés d'un même groupe » du manuel utilisateur (lettrage,
/// carnet d'adresses, proposition de fournisseur), assumées, soit 15 + 3 = 18 ;
/// − 1 le 2026-12-27, Story 77-7 : le chapitre « Comptabilité multi-devises » ne donne plus
/// la route du réglage, décrite au guide de l'API, soit 18 − 1 = 17 ;
/// − 1 le 2026-12-28, Story 77-21 : le chapitre « Mise à jour de Kesh » ne donne plus
/// la route de l'adresse de la société, soit 17 − 1 = 16).
/// Un motif qui cesserait de voir
/// un site rougit (A-9, B10 : `>=` laissait passer une occurrence perdue).
const MULTI_SOCIETE_TOTAL: usize = 16;

/// **G18** (#127) — une installation porte une société : la documentation
/// utilisateur ne promet pas le contraire. Chaque occurrence de
/// [`MULTI_SOCIETE`] (texte normalisé, [`normaliser`]) tombe dans un fragment
/// de [`MULTI_SOCIETE_ASSUME`] ; chaque fragment est encore trouvé (exemption
/// morte → rouge) ; la phrase positive « une instance par dossier » figure au
/// manuel d'administration.
#[test]
fn une_installation_une_societe() {
    let motifs: Vec<Regex> = MULTI_SOCIETE
        .iter()
        .map(|m| Regex::new(m).unwrap())
        .collect();
    let mut erreurs = Vec::new();
    let mut total = 0;
    let mut admin = String::new();
    for (nom, brut) in documentation_utilisateur() {
        // Le site n'a pas de commentaire LaTeX : `%` y est du texte (« 100 % »).
        let texte = if nom.ends_with(".html") {
            normaliser(&texte_de_page(&brut))
        } else {
            normaliser(&manuel::sans_commentaires(&brut))
        };
        if nom == "docs/manual/fr/admin-manual.tex" {
            admin = texte.clone();
        }
        let fragments: Vec<&str> = MULTI_SOCIETE_ASSUME
            .iter()
            .filter(|(f, _)| *f == nom)
            .map(|(_, frag)| *frag)
            .collect();
        let mut couverts: Vec<(usize, usize)> = Vec::new();
        for frag in &fragments {
            let n = texte.matches(frag).count();
            if n != 1 {
                erreurs.push(format!(
                    "{nom} : fragment assumé trouvé {n} fois (1 attendue) : « {frag} »"
                ));
            }
            couverts.extend(texte.match_indices(frag).map(|(i, f)| (i, i + f.len())));
        }
        for motif in &motifs {
            for m in motif.find_iter(&texte) {
                total += 1;
                if !couverts
                    .iter()
                    .any(|(d, f)| m.start() >= *d && m.end() <= *f)
                {
                    let d = texte[..m.start()]
                        .char_indices()
                        .rev()
                        .nth(50)
                        .map_or(0, |(i, _)| i);
                    let f = (m.end() + 50).min(texte.len());
                    let f = (f..=texte.len())
                        .find(|i| texte.is_char_boundary(*i))
                        .unwrap();
                    erreurs.push(format!("{nom} : « {} » — …{}…", m.as_str(), &texte[d..f]));
                }
            }
        }
    }
    // Anti-test-muet : les motifs voient exactement les occurrences assumées.
    if total != MULTI_SOCIETE_TOTAL {
        erreurs.push(format!(
            "{total} occurrence(s) du motif, {MULTI_SOCIETE_TOTAL} attendues : motif muet ou site neuf"
        ));
    }
    if !admin.contains("une instance par dossier") {
        erreurs
            .push("admin-manual.tex : phrase positive « une instance par dossier » absente".into());
    }
    assert!(
        erreurs.is_empty(),
        "G18 — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// **#2044** — sonde : « deux sociétés » est un motif de [`MULTI_SOCIETE`] (« deux sociétés de
/// l'installation » rougit), et le site assumé ne l'est que par son fragment.
#[test]
fn sonde_deux_societes() {
    let vu = |t: &str| {
        MULTI_SOCIETE
            .iter()
            .any(|m| Regex::new(m).unwrap().is_match(t))
    };
    assert!(vu("Kesh tient deux sociétés de l'installation"));
    assert!(vu("deux entreprises"));
    assert!(!vu("deux sociétaires"));
    // #1943 : les formes anglaises.
    for oui in [
        "Multi-company",
        "multicompany",
        "another company",
        "a second company",
        "several companies",
    ] {
        assert!(vu(oui), "{oui}");
    }
    for html in [
        "another <strong>company</strong>",
        "deux&nbsp;sociétés",
        "several<br />companies",
    ] {
        assert!(vu(&normaliser(&texte_de_page(html))), "{html}");
    }
    for non in ["your company", "accompany", "one company per installation"] {
        assert!(!vu(non), "{non}");
    }
    // Chaque fragment assumé « deux sociétés » est un vrai site du motif : sans lui,
    // l'exemption serait morte (ou le motif muet sur elle).
    let motifs: Vec<Regex> = MULTI_SOCIETE
        .iter()
        .map(|m| Regex::new(m).unwrap())
        .collect();
    let assumes: Vec<_> = MULTI_SOCIETE_ASSUME
        .iter()
        .filter(|(_, f)| f.starts_with("deux sociétés"))
        .collect();
    assert_eq!(assumes.len(), 3, "{assumes:?}");
    for (doc, fragment) in assumes {
        assert!(
            motifs.iter().any(|m| m.is_match(fragment)),
            "{doc} : le fragment assumé n'est vu par aucun motif : « {fragment} »"
        );
    }
}

/// **G18-bis** (#127, revue de code P1 A-6) — le manuel utilisateur dit comment
/// on entre dans Kesh : aucune invitation par e-mail (il n'en existe pas — le
/// compte est créé par l'administrateur, `CreateUserRequest`), aucune connexion
/// par e-mail (on se connecte par son identifiant, `LoginRequest`), aucun
/// renvoi à un écran de changement de mot de passe en session (il n'en existe
/// pas). Les motifs interdits se lisent à l'infinitif comme à l'impératif, la
/// forme des étapes du manuel. Sur le texte normalisé, commentaires retirés.
#[test]
fn le_manuel_utilisateur_dit_comment_on_entre() {
    let texte = normaliser(&manuel::sans_commentaires(&lire(
        "docs/manual/fr/user-manual.tex",
    )));
    let mut erreurs = Vec::new();
    for interdit in [
        r"(?i)invitation par (?:e-?mail|courriel)",
        r"(?i)sais(?:ir|issez) votre (?:adresse )?(?:e-?mail|courriel|adresse électronique) et votre mot de passe",
        r"(?i)pass(?:ez|er) par votre compte une fois connecté",
    ] {
        if let Some(m) = Regex::new(interdit).unwrap().find(&texte) {
            erreurs.push(format!("« {} »", m.as_str()));
        }
    }
    for exige in [
        "Saisissez votre Identifiant (nom d'utilisateur) et votre mot de passe",
        "L'administrateur crée votre compte",
    ] {
        if !texte.contains(exige) {
            erreurs.push(format!("phrase absente : « {exige} »"));
        }
    }
    assert!(
        erreurs.is_empty(),
        "G18-bis — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// Les textes d'écran et commentaires du catalogue fr-CH et du panneau de
/// sauvegarde que le motif [`MULTI_SOCIETE`] attrape, **assumés**. La sauvegarde
/// d'une installation ne dit plus « toutes les sociétés » : une instance ne tient
/// qu'une société (décision du Project Lead du 2026-12-03, appliquée par la
/// Story 94-1, #1858), le texte de `admin-backup-page-description` et son repli
/// disent « la société ». Il ne reste ici que le nom de colonne du catalogue ;
/// l'entrée du panneau de sauvegarde
/// garde ce fichier **dans la liste scannée** : une promesse « toutes les sociétés »
/// qui y reviendrait rougirait. Les locales de-CH, it-CH et en-CH ne sont pas lues
/// (motif français) : leurs textes sont couverts par un contrôle de la Story 94-1.
const ECRANS_ASSUMES: &[(&str, &str)] = &[
    // Nom de colonne, dans un commentaire du catalogue.
    (
        "crates/kesh-i18n/locales/fr-CH/messages.ftl",
        "locale = companies.accounting_language",
    ),
    // Commentaire de tête du composant, réécrit par la Story 94-1 : le fragment neutre
    // tient `AdminBackupPanel.svelte` dans la liste scannée sans rien assumer.
    (
        "frontend/src/lib/features/admin-backup/AdminBackupPanel.svelte",
        "c'est l'installation COMPLÈTE",
    ),
];

/// **G18-ter** (#127, revue de code P2 A2-5) — dans le catalogue fr-CH et le
/// panneau de sauvegarde, chaque occurrence du motif [`MULTI_SOCIETE`] tombe dans
/// un fragment de [`ECRANS_ASSUMES`], et chaque fragment est trouvé une et une
/// seule fois : une promesse multi-société ajoutée à l'écran rougit, une
/// exemption morte aussi.
#[test]
fn les_ecrans_multi_societe_sont_assumes() {
    let motifs: Vec<Regex> = MULTI_SOCIETE
        .iter()
        .map(|m| Regex::new(m).unwrap())
        .collect();
    let mut erreurs = Vec::new();
    let blancs = Regex::new(r"\s+").unwrap();
    let mut fichiers: Vec<&str> = ECRANS_ASSUMES.iter().map(|(f, _)| *f).collect();
    fichiers.dedup();
    for nom in fichiers {
        let texte = blancs.replace_all(&lire(nom), " ").into_owned();
        assert!(texte.len() > 1000, "{nom} lu à vide");
        let mut couverts = Vec::new();
        for (_, frag) in ECRANS_ASSUMES.iter().filter(|(f, _)| *f == nom) {
            let n = texte.matches(frag).count();
            if n != 1 {
                erreurs.push(format!(
                    "{nom} : fragment assumé trouvé {n} fois (1 attendue) : « {frag} »"
                ));
            }
            couverts.extend(texte.match_indices(frag).map(|(i, f)| (i, i + f.len())));
        }
        for motif in &motifs {
            for m in motif.find_iter(&texte) {
                if !couverts
                    .iter()
                    .any(|(d, f)| m.start() >= *d && m.end() <= *f)
                {
                    erreurs.push(format!(
                        "{nom} : « {} » hors des fragments assumés",
                        m.as_str()
                    ));
                }
            }
        }
    }
    assert!(
        erreurs.is_empty(),
        "G18-ter — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// **G18-ter, sonde** (Story 94-1, #1858) — le panneau de sauvegarde reste dans la liste
/// scannée par [`les_ecrans_multi_societe_sont_assumes`] : sans entrée, il en sortirait et une
/// promesse « toutes les sociétés » y reviendrait sans rougir.
#[test]
fn le_panneau_de_sauvegarde_reste_scanne_par_g18_ter() {
    assert!(
        ECRANS_ASSUMES
            .iter()
            .any(|(f, _)| f.ends_with("admin-backup/AdminBackupPanel.svelte")),
        "AdminBackupPanel.svelte n'est plus dans ECRANS_ASSUMES : il sortirait de la garde G18-ter"
    );
}

/// **#1858** (Story 94-1) — le texte de la sauvegarde complète ne parle plus de plusieurs
/// sociétés, aux quatre locales (G18-ter ne lit que le français) : une instance ne tient qu'une
/// société (décision du Project Lead du 2026-12-03).
#[test]
fn la_sauvegarde_complete_ne_parle_plus_de_plusieurs_societes() {
    let motif =
        Regex::new(r"(?i)toutes les sociétés|alle Firmen|tutte le società|all companies").unwrap();
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let chemin = format!("crates/kesh-i18n/locales/{locale}/messages.ftl");
        let texte = lire(&chemin);
        let ligne = texte
            .lines()
            .find(|l| l.starts_with("admin-backup-page-description = "))
            .unwrap_or_else(|| panic!("{locale} : admin-backup-page-description absente"));
        assert!(
            !motif.is_match(ligne),
            "{locale} : la sauvegarde complète parle encore de plusieurs sociétés : {ligne}"
        );
    }
}

/// Les deux seules lignes de puce admises en `keshPrimaryLight` (#2207), comparées
/// exactement, blancs de tête et de fin retirés : une autre ligne `label=` qui nomme le
/// bleu clair (un texte, par exemple) est fautive.
const PUCES_BLEU_CLAIR: [&str; 2] = [
    "label=\\color{keshPrimaryLight}\\textbullet,",
    "label=\\color{keshPrimaryLight}--,",
];

/// Lignes de `kesh-style.sty` qui emploient `keshPrimaryLight` hors des seuls emplois
/// admis (#2207) : rend `(numéro de ligne, texte)` de chaque ligne fautive.
///
/// Admises : les deux puces ([`PUCES_BLEU_CLAIR`]), la définition de la couleur
/// (`\definecolor{keshPrimaryLight}`) et les lignes de commentaire (premier caractère non
/// blanc `%`). Toute autre ligne qui la nomme est un texte en bleu clair (3,68:1 sur
/// blanc, 2,37:1 sur la couverture), refusé.
fn lignes_bleu_clair_hors_puces(texte: &str) -> Vec<(usize, String)> {
    texte
        .lines()
        .enumerate()
        .filter(|(_, ligne)| ligne.contains("keshPrimaryLight"))
        .filter(|(_, ligne)| {
            let l = ligne.trim_start();
            !(PUCES_BLEU_CLAIR.contains(&l.trim_end())
                || l.starts_with("\\definecolor{keshPrimaryLight}")
                || l.starts_with('%'))
        })
        .map(|(i, ligne)| (i + 1, ligne.to_string()))
        .collect()
}

/// La fonction de tri de #2207, éprouvée sur texte fabriqué.
#[test]
fn lignes_bleu_clair_hors_puces_trie_les_lignes() {
    let texte = "{\\sffamily\\large\\bfseries\\color{keshPrimaryLight}}\n\
                 urlcolor = keshPrimaryLight,\n\
                 \x20   label=\\color{keshPrimaryLight}\\textbullet,\n\
                 \\definecolor{keshPrimaryLight}{HTML}{3B82F6}\n\
                 \x20 % keshPrimaryLight reste aux puces\n\
                 \\color{keshPrimary}\n\
                 \x20   label=\\color{keshPrimaryLight}Texte en bleu clair,\n\
                 \x20   label=\\color{keshPrimaryLight}--,\n";
    let fautives: Vec<usize> = lignes_bleu_clair_hors_puces(texte)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(fautives, vec![1, 2, 7]);
}

/// **#2207** — dans la feuille de style des manuels, le bleu clair `keshPrimaryLight` ne
/// sert plus qu'aux puces : titres `\paragraph`, liens, chemins `\keshpath` passent en
/// `keshPrimary`, l'étiquette du type de manuel en couverture en blanc. Une ligne de
/// texte qui reprendrait le bleu clair rougit, numéro et texte nommés.
#[test]
fn kesh_style_bleu_clair_reserve_aux_puces() {
    let sty = lire("docs/manual/shared/kesh-style.sty");
    // Positif : le fichier lu porte bien les deux puces en bleu clair.
    let puces = sty
        .lines()
        .filter(|l| PUCES_BLEU_CLAIR.contains(&l.trim()))
        .count();
    assert_eq!(
        puces, 2,
        "kesh-style.sty : deux puces en keshPrimaryLight attendues"
    );
    let fautives = lignes_bleu_clair_hors_puces(&sty);
    assert!(
        fautives.is_empty(),
        "kesh-style.sty : keshPrimaryLight hors des puces (#2207) :\n{}",
        fautives
            .iter()
            .map(|(n, l)| format!("  :{n} {l}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// Version publiée que portent les manuels : argument de `\providecommand{\keshVersion}`
/// dans `docs/manual/shared/kesh-style.sty` (point 4-bis du `CLAUDE.md`).
fn version_des_manuels() -> String {
    let sty = lire("docs/manual/shared/kesh-style.sty");
    let re = Regex::new(r"\\providecommand\{\\keshVersion\}\{([^}]+)\}").unwrap();
    let version = re
        .captures(&sty)
        .unwrap_or_else(|| panic!("\\keshVersion introuvable dans kesh-style.sty"))[1]
        .to_string();
    // Positif : une version X.Y.Z, non un gabarit.
    assert!(
        Regex::new(r"^\d+\.\d+\.\d+$").unwrap().is_match(&version),
        "\\keshVersion n'est pas une version X.Y.Z : {version:?}"
    );
    version
}

/// **G19** (release 0.13.0) — une URL `raw.githubusercontent.com/guycorbaz/kesh/<réf>/…`
/// que le lecteur recopie (compose, `.env.example`, scripts Synology) désigne le **tag de
/// la version publiée**, `v<\keshVersion>`, jamais `main` ni une autre réf.
///
/// Pourquoi : `main` peut être en avance sur l'image publiée — un compose ou un gabarit
/// `.env` de `main` s'emploierait alors avec une image qui ne le comprend pas. Les URL
/// vivent dans des `lstlisting`, où la macro `\keshVersion` ne s'étend pas : la version
/// y est écrite en dur, et ce test la tient égale à la macro. Au bump de `\keshVersion`
/// (point 4-bis), il rougit tant que les URL n'ont pas suivi.
#[test]
fn les_url_raw_du_depot_pointent_sur_la_version_publiee() {
    let attendue = format!("v{}", version_des_manuels());
    let re = Regex::new(r"raw\.githubusercontent\.com/guycorbaz/kesh/([^/\s\x22'`)]+)").unwrap();
    let mut sources = fichiers_sous("docs/manual", &|n| n.ends_with(".tex"));
    sources.push(racine().join("README.md"));
    sources.extend(fichiers_sous("website", &|n| {
        n.ends_with(".html") || n.ends_with(".md")
    }));
    let mut vues = 0;
    let mut erreurs = Vec::new();
    for chemin in &sources {
        let texte = std::fs::read_to_string(chemin)
            .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()));
        for (n, ligne) in texte.lines().enumerate() {
            for c in re.captures_iter(ligne) {
                vues += 1;
                if c[1] != attendue {
                    erreurs.push(format!(
                        "{}:{} — réf « {} », attendu « {attendue} »",
                        chemin.display(),
                        n + 1,
                        &c[1]
                    ));
                }
            }
        }
    }
    // Positif : les quatre URL du manuel d'administration (compose, `.env.example`,
    // et les deux `DEPOT=` de Synology) ont bien été lues.
    assert!(vues >= 4, "URL raw du dépôt lues : {vues}");
    assert!(
        erreurs.is_empty(),
        "G19 — {} URL hors du tag {attendue} :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// Les trois autres formes de version que porte le site (#1942) : le lien d'un fichier de
/// release (`releases/download/vX.Y.Z/`), celui d'une page du dépôt (`guycorbaz/kesh/blob/vX.Y.Z/`)
/// et l'image Docker (`gcorbaz/kesh:X.Y.Z`). Rend, pour chaque ligne et chaque occurrence, la
/// version lue **sans** « v » ; le motif exige trois nombres, donc un gabarit `kesh:X.Y.Z`
/// ou `kesh:latest` n'est pas une version et n'est pas lu.
fn versions_du_site(texte: &str) -> Vec<(usize, &'static str, String)> {
    let formes: [(&'static str, Regex); 4] = [
        (
            "fichier",
            Regex::new(r"releases/download/v\d+\.\d+\.\d+/[^\s\x22'<>)]*?-(\d+\.\d+\.\d+)\.pdf")
                .unwrap(),
        ),
        (
            "releases/download",
            Regex::new(r"releases/download/v(\d+\.\d+\.\d+)/").unwrap(),
        ),
        (
            "blob",
            Regex::new(r"guycorbaz/kesh/blob/v(\d+\.\d+\.\d+)/").unwrap(),
        ),
        (
            "image",
            Regex::new(r"gcorbaz/kesh:(\d+\.\d+\.\d+)").unwrap(),
        ),
    ];
    let mut out = Vec::new();
    for (n, ligne) in texte.lines().enumerate() {
        for (nom, re) in &formes {
            for c in re.captures_iter(ligne) {
                out.push((n + 1, *nom, c[1].to_string()));
            }
        }
    }
    out
}

/// **G19 (suite, #1942)** — les liens de fichiers de release, de pages du dépôt et l'image
/// Docker du site (`website/`, `.html` et `.md`) et du `README.md` portent la version
/// publiée, **nom de fichier PDF compris** (`…/v0.28.0/kesh-brochure-0.28.0.pdf`).
/// Angle mort assumé : un lien vers un fichier qui ne finit pas par `-X.Y.Z.pdf` n'a que sa
/// version de dossier contrôlée. Les manuels n'entrent pas : ils citent légitimement d'anciennes images
/// (`mise-a-jour-de-kesh.tex`). Positifs : au moins 40 `releases/download`, 2 `blob` et
/// 2 images lues, sinon la garde est muette.
#[test]
fn les_liens_de_version_du_site_pointent_sur_la_version_publiee() {
    let attendue = version_des_manuels();
    let mut sources = fichiers_sous("website", &|n| n.ends_with(".html") || n.ends_with(".md"));
    sources.push(racine().join("README.md"));
    let mut comptes = std::collections::BTreeMap::<&str, usize>::new();
    let mut erreurs = Vec::new();
    for chemin in &sources {
        let texte = std::fs::read_to_string(chemin)
            .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()));
        for (n, forme, version) in versions_du_site(&texte) {
            *comptes.entry(forme).or_default() += 1;
            if version != attendue {
                erreurs.push(format!(
                    "{}:{n} — {forme} en {version}, attendu {attendue}",
                    chemin.display()
                ));
            }
        }
    }
    for (forme, minimum) in [
        ("releases/download", 40),
        ("fichier", 40),
        ("blob", 2),
        ("image", 2),
    ] {
        let vues = comptes.get(forme).copied().unwrap_or(0);
        assert!(
            vues >= minimum,
            "G19 — {forme} : {vues} lus, {minimum} attendus"
        );
    }
    assert!(
        erreurs.is_empty(),
        "G19 — {} lien(s) de version hors de {attendue} :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// Sondes de [`versions_du_site`] sur texte fabriqué : une version juste ne rougit pas,
/// une périmée est lue avec sa ligne, un gabarit `X.Y.Z` ou `latest` n'est pas une version.
#[test]
fn sonde_des_liens_de_version_du_site() {
    let texte = "ok https://github.com/guycorbaz/kesh/releases/download/v0.28.0/a.pdf\n\
                 vieux https://github.com/guycorbaz/kesh/releases/download/v0.26.1/a.pdf\n\
                 nom https://github.com/guycorbaz/kesh/releases/download/v0.28.0/kesh-brochure-0.27.0.pdf\n\
                 page https://github.com/guycorbaz/kesh/blob/v0.25.0/x\n\
                 image gcorbaz/kesh:0.24.0 et gcorbaz/kesh:X.Y.Z et gcorbaz/kesh:latest";
    let lues = versions_du_site(texte);
    let perimees: Vec<_> = lues.iter().filter(|(_, _, v)| v != "0.28.0").collect();
    assert_eq!(lues.len(), 6, "{lues:?}");
    assert_eq!(
        perimees
            .iter()
            .map(|(n, f, v)| (*n, *f, v.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (2, "releases/download", "0.26.1"),
            (3, "fichier", "0.27.0"),
            (4, "blob", "0.25.0"),
            (5, "image", "0.24.0")
        ]
    );
}

/// Numéros de ligne (à partir de 1) des mentions de story de `texte` : « Story N-N » (sur une
/// ligne ou coupée entre « Story » et le numéro) et le **numéro nu** `NN-Nx` (lettre minuscule
/// obligatoire : `88-1b`, `84-3a`, `39-11a2`).
///
/// Faux positifs de la forme nue, **inventoriés** : une plage de classe `[0-9a-f]` (précédée de
/// `[`), un numéro collé à un mot ou à un tiret (`ab88-1b`, `x-88-1b`), une date ISO suivie de `T`
/// (majuscule : le motif est sensible à la casse). Les plages « 1-30, 31-60 » n'ont pas de lettre.
fn mentions_de_story(texte: &str) -> Vec<usize> {
    let mot = Regex::new(r"\bStor(?:y|ies)\s+\d+[-.]\d+").unwrap();
    let nu = Regex::new(r"(?:^|[^\w\[-])(\d{1,3}-\d{1,2}[a-z]\d?)\b").unwrap();
    let ligne = |pos: usize| texte[..pos].matches('\n').count() + 1;
    let mut out: Vec<usize> = mot.find_iter(texte).map(|m| ligne(m.start())).collect();
    out.extend(
        nu.captures_iter(texte)
            .map(|c| ligne(c.get(1).unwrap().start())),
    );
    out.sort_unstable();
    out.dedup();
    out
}

/// **#1274** — le guide de l'API et les chapitres des manuels (hors commentaires `%`, qui ne
/// vont pas au PDF) ne nomment aucune story : l'intégrateur et l'utilisateur lisent des
/// numéros de release (règle du `CLAUDE.md`), qu'ils portent le mot « Story » ou soient nus
/// (`88-1b`). Angle mort assumé : un numéro nu sans lettre (`83-4`) ou écrit « Epic 83 » ne se
/// voit pas ; `README.md`, `website/` et `CHANGELOG.md` ne sont pas lus (R1-10, à l'orchestrateur).
#[test]
fn les_documents_de_lecteur_ne_nomment_aucune_story() {
    let guide = lire("docs/api-external.md");
    assert!(guide.lines().count() > 1000, "guide de l'API lu à vide");
    let mut erreurs: Vec<String> = mentions_de_story(&guide)
        .into_iter()
        .map(|n| format!("docs/api-external.md:{n}"))
        .collect();
    let chapitres = fichiers_sous("docs/manual/fr", &|n| n.ends_with(".tex"));
    assert!(chapitres.len() > 20, "chapitres lus : {}", chapitres.len());
    for chemin in chapitres {
        let brut = std::fs::read_to_string(&chemin)
            .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()));
        let sans = manuel::sans_commentaires(&brut);
        erreurs.extend(
            mentions_de_story(&sans)
                .into_iter()
                .map(|n| format!("{}:{n} (hors commentaires)", chemin.display())),
        );
    }
    assert!(
        erreurs.is_empty(),
        "#1274 — {} mention(s) de story :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// Sonde de [`mentions_de_story`] : une mention, une mention coupée sur deux lignes et une
/// mention au pluriel rougissent ; une phrase sans numéro, non.
#[test]
fn sonde_des_mentions_de_story() {
    assert_eq!(
        mentions_de_story("(*Story 81-1c*) puis\nStory\n83-4a"),
        vec![1, 2, 3]
    );
    assert_eq!(mentions_de_story("Stories 5.4 et 5.5"), vec![1]);
    assert!(mentions_de_story("depuis la v0.27.0, voir l'histoire du projet").is_empty());
    // Le numéro nu (sans le mot « Story ») rougit, avec ou sans suffixe numérique.
    assert_eq!(
        mentions_de_story("depuis la 88-1b\net 39-11a2, écarts de 84-3a."),
        vec![1, 2]
    );
    // Faux positifs inventoriés : classe de caractères, date, plage, tiret collé.
    assert!(mentions_de_story("[0-9a-f] 2026-12-21T10:00 1-30, 31-60 ab88-1b x-88-1b").is_empty());
    // Un commentaire LaTeX ne va pas au PDF : il ne compte pas.
    let sans = manuel::sans_commentaires("texte % Story 81-1c\nsuite\n");
    assert!(mentions_de_story(&sans).is_empty());
}

/// **G20** (#616, #617, #619 — Story 26-3) — le manuel ne fait plus chercher une case
/// « Compte de banque » au plan comptable ni ne promet le CAMT.053 de « toutes les
/// banques suisses », et l'écran d'import dit « CAMT.053 ou CSV ».
///
/// **Négatives ciblées sur la forme du défaut, sensibles à la casse**, sur la source
/// `.tex` **brute** des trois manuels français : « son propre compte de banque » est
/// juste (six sites des manuels, six messages `fr-CH`) et ne doit pas rougir — une
/// garde insensible à la casse frapperait du texte correct et serait « réparée » en
/// devenant muette. `[\s~]+` entre les mots : ni un retour à la ligne de source ni
/// l'espace insécable LaTeX `~` ne contournent la garde (`\s` couvre U+00A0 et
/// U+202F). La forme `[Tt]outes les banques suisses` interdit aussi « toutes les
/// banques suisses ne le proposent pas » : le manuel écrit « la plupart … pas
/// toutes ».
///
/// **Catalogues** : dans chacun des quatre, `bank-import-labels-drop-zone` contient
/// `CSV` et `bank-import-labels-page-title` ne contient pas `CAMT.053` ; l'écran lit
/// aussi ces deux clés pour son `aria-label` et son `<title>`.
///
/// **Positives adossées** : `propre compte de banque` et `Compte comptable lié`
/// (la phrase « comment un compte devient compte bancaire ») au manuel utilisateur ;
/// `SAUVEGARDE_RESEAU=proxy` et `SAUVEGARDE_SERVICE=` (listings du compose adapté) au
/// manuel d'administration — la prose `SAUVEGARDE_SERVICE (kesh-api)` est tenue par
/// G16 (g) ; chaque catalogue lu porte plus de 1000 clés.
///
/// **Angles morts écrits** : `\textit{…}`, `\keshpath{…}`, `\enquote{…}` autour de
/// « Compte de banque » (aucun employé par les manuels) ; les replis Svelte des deux
/// clés (non lus ici, égaux à la valeur `fr-CH` au 2026-10-11) ; le PDF (contrôles
/// `occ` journalisés au Dev Agent Record de la story).
#[test]
fn le_manuel_et_l_ecran_d_import_disent_vrai() {
    let negatives: [(&str, &str); 3] = [
        (
            r"\\(?:textbf|emph)\{Compte[\s~]+de[\s~]+banque\}",
            "case « Compte de banque » du plan comptable, inexistante (#616)",
        ),
        (
            r"«[\s~]*Compte[\s~]+de[\s~]+banque[\s~]*»",
            "case « Compte de banque » du plan comptable, inexistante (#616)",
        ),
        (
            r"[Tt]outes[\s~]+les[\s~]+banques[\s~]+suisses",
            "le CAMT.053 présenté comme universel (#617)",
        ),
    ];
    let mut erreurs = Vec::new();
    for (nom, texte) in manuels_fr() {
        for (re, quoi) in &negatives {
            for m in Regex::new(re).unwrap().find_iter(&texte) {
                let ligne = texte[..m.start()].matches('\n').count() + 1;
                erreurs.push(format!("{nom}:{ligne} — {quoi} : « {} »", m.as_str()));
            }
        }
    }
    let positives: [(&str, &str); 4] = [
        (
            "docs/manual/fr/user-manual.tex",
            r"propre[\s~]+compte[\s~]+de[\s~]+banque",
        ),
        (
            "docs/manual/fr/user-manual.tex",
            r"Compte[\s~]+comptable[\s~]+lié",
        ),
        (
            "docs/manual/fr/admin-manual.tex",
            r"SAUVEGARDE_RESEAU=proxy",
        ),
        ("docs/manual/fr/admin-manual.tex", r"SAUVEGARDE_SERVICE="),
    ];
    for (fichier, re) in positives {
        if !Regex::new(re).unwrap().is_match(&lire(fichier)) {
            erreurs.push(format!(
                "{fichier} : « {re} » absent (lecture à vide, ou phrase retirée)"
            ));
        }
    }
    for locale in ["fr-CH", "de-CH", "en-CH", "it-CH"] {
        let c = catalogue(locale);
        assert!(
            c.len() > 1000,
            "catalogue {locale} : {} clés, lu à vide ?",
            c.len()
        );
        match c.get("bank-import-labels-drop-zone") {
            Some(v) if v.contains("CSV") => {}
            autre => erreurs.push(format!(
                "{locale} : bank-import-labels-drop-zone ne dit pas « CSV » ({autre:?}) (#617)"
            )),
        }
        match c.get("bank-import-labels-page-title") {
            Some(v) if !v.contains("CAMT.053") => {}
            autre => erreurs.push(format!(
                "{locale} : bank-import-labels-page-title dit « CAMT.053 » ou manque ({autre:?}) (#617)"
            )),
        }
    }
    assert!(
        erreurs.is_empty(),
        "G20 — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// Version de Rust lue dans un texte de configuration : la mineure `X.Y` et, s'il est
/// écrit, le patch `Z`.
#[derive(Debug, PartialEq, Eq)]
struct VersionRust {
    mineure: String,
    patch: Option<String>,
}

/// Découpe `X.Y` ou `X.Y.Z` — rien d'autre — en [`VersionRust`].
fn version_rust(texte: &str) -> Option<VersionRust> {
    static FORME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d+\.\d+)(?:\.(\d+))?$").unwrap());
    FORME.captures(texte).map(|c| VersionRust {
        mineure: c[1].to_string(),
        patch: c.get(2).map(|p| p.as_str().to_string()),
    })
}

/// Retient l'unique ligne de `texte` que reconnaît `motif` ; zéro ou plusieurs lignes
/// rendent un refus explicite, nommé par `quoi` et `fichier`.
fn ligne_unique<'a>(
    texte: &'a str,
    motif: &Regex,
    fichier: &str,
    quoi: &str,
    absent: &str,
) -> Result<&'a str, String> {
    let lignes: Vec<&str> = texte.lines().filter(|l| motif.is_match(l)).collect();
    match lignes.as_slice() {
        [une] => Ok(une),
        [] => Err(format!("{fichier} : {absent}")),
        plusieurs => Err(format!(
            "{fichier} : {} lignes {quoi}, une seule attendue",
            plusieurs.len()
        )),
    }
}

/// **Fonction pure de G21** (#697, Story 31-3) — extrait la version de Rust de l'étape
/// `FROM rust:` du `Dockerfile` et le `channel` de `rust-toolchain.toml`, et dit s'ils
/// s'accordent. Rend les deux versions lues (`Dockerfile`, puis toolchain) ou un message
/// qui nomme l'écart.
///
/// Règle (AC7) :
/// - **Dockerfile** : lignes `FROM rust:` (ou `FROM ${REGISTRY}/rust:`, le registre des
///   images de base passé en `ARG`, C-31-2-3) non commentées, `FROM` sans égard à la casse
///   (une instruction Dockerfile l'est) ; exactement une. Le tag est `X.Y[.Z]`, suivi ou
///   non de `-<suffixe>` (`1.97-bookworm`, `1.97.1-bookworm`, `1.97`), puis éventuellement
///   de `AS <nom>`. Un tag sans mineure (`1-bookworm`, `bookworm`, `latest`) est refusé.
/// - **`rust-toolchain.toml`** : lignes `channel = …` non commentées ; exactement une ; la
///   valeur, entre guillemets doubles ou simples, est `X.Y` ou `X.Y.Z` (`stable`,
///   `nightly`, `beta` sont refusés).
/// - **Comparaison** : mineures égales ; patchs égaux si les deux en portent un — sinon le
///   patch n'est pas comparé, le `Dockerfile` suivant la convention du tag mineur
///   (C-31-3-2).
///
/// **Angles morts écrits** : une image tirée par `FROM --platform=… rust:…`, par une
/// variable autre que le préfixe `${REGISTRY}/` (`FROM ${IMAGE}`, `FROM ${X}/rust:…`) ou
/// par un digest (`rust:1.97@sha256:…`) n'est pas
/// reconnue — la première et la deuxième rendent « aucune ligne », la troisième « sans
/// mineure » : un refus explicite, jamais un vert muet. Une table `[toolchain]` écrite en
/// ligne (`toolchain = { channel = … }`) rend « absent ».
fn rust_versions_accordees(
    dockerfile: &str,
    toolchain: &str,
) -> Result<(VersionRust, VersionRust), String> {
    // Le préfixe `${REGISTRY}/` (l'`ARG` du registre des images de base, C-31-2-3) est le
    // seul admis : toute autre variable reste un angle mort refusé.
    static FROM_RUST: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\s*FROM\s+(?:\$\{REGISTRY\}/)?rust:").unwrap());
    static TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^\s*FROM\s+(?:\$\{REGISTRY\}/)?rust:(\S+)(?:\s+AS\s+\S+)?\s*$").unwrap()
    });
    static VERSION_DU_TAG: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d+\.\d+(?:\.\d+)?)(?:-[A-Za-z0-9._-]+)?$").unwrap());
    static CHANNEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*channel\s*=").unwrap());
    static VALEUR_DU_CHANNEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^\s*channel\s*=\s*(?:"([^"]*)"|'([^']*)')\s*(?:#.*)?$"#).unwrap()
    });

    // Dockerfile : une seule étape `FROM rust:`, d'un tag X.Y[.Z][-suffixe].
    let ligne = ligne_unique(
        dockerfile,
        &FROM_RUST,
        "Dockerfile",
        "`FROM rust:`",
        "aucune ligne `FROM rust:` non commentée",
    )?;
    let tag = TAG
        .captures(ligne)
        .map(|c| c[1].to_string())
        .ok_or_else(|| format!("Dockerfile : ligne `FROM rust:` illisible : « {ligne} »"))?;
    let docker = VERSION_DU_TAG
        .captures(&tag)
        .and_then(|c| version_rust(&c[1]))
        .ok_or_else(|| {
            format!("Dockerfile : tag `rust:{tag}` sans mineure X.Y (attendu `X.Y[.Z][-suffixe]`)")
        })?;

    // rust-toolchain.toml : un seul `channel`, numérique.
    let ligne = ligne_unique(
        toolchain,
        &CHANNEL,
        "rust-toolchain.toml",
        "`channel`",
        "`channel` absent",
    )?;
    let valeur = VALEUR_DU_CHANNEL
        .captures(ligne)
        .and_then(|c| c.get(1).or_else(|| c.get(2)))
        .map(|v| v.as_str().to_string())
        .ok_or_else(|| format!("rust-toolchain.toml : ligne `channel` illisible : « {ligne} »"))?;
    let chaine = version_rust(&valeur).ok_or_else(|| {
        format!(
            "rust-toolchain.toml : `channel = \"{valeur}\"` non numérique (attendu X.Y ou X.Y.Z)"
        )
    })?;

    if docker.mineure != chaine.mineure {
        return Err(format!(
            "désaccord de mineure : Dockerfile `rust:{tag}` contre rust-toolchain.toml `{valeur}`"
        ));
    }
    if let (Some(a), Some(b)) = (&docker.patch, &chaine.patch)
        && a != b
    {
        return Err(format!(
            "désaccord de patch : Dockerfile `rust:{tag}` contre rust-toolchain.toml `{valeur}`"
        ));
    }
    Ok((docker, chaine))
}

/// G21 — cas de la fonction pure (AC7) : accords et chaque branche de refus, chacune
/// reconnue à un fragment de son message (un refus pour une autre raison ne compte pas).
#[test]
fn g21_la_regle_d_accord_dockerfile_toolchain() {
    const TC_1971: &str = "[toolchain]\nchannel = \"1.97.1\"\n";
    // (Dockerfile, rust-toolchain.toml, Ok(()) ou fragment attendu du message d'erreur)
    let cas: [(&str, &str, Result<(), &str>); 19] = [
        ("FROM rust:1.97-bookworm\n", TC_1971, Ok(())),
        (
            "ARG REGISTRY=docker.io/library\nFROM ${REGISTRY}/rust:1.97-bookworm AS rust-builder\n",
            TC_1971,
            Ok(()),
        ),
        (
            "FROM ${REGISTRY}/rust:1.96-bookworm\n",
            TC_1971,
            Err("mineure"),
        ),
        (
            "FROM ${IMAGE}/rust:1.97-bookworm\n",
            TC_1971,
            Err("aucune ligne"),
        ),
        (
            "FROM rust:1.97.1-bookworm AS rust-builder\n",
            TC_1971,
            Ok(()),
        ),
        ("FROM rust:1.97-bookworm\n", "channel = \"1.97\"\n", Ok(())),
        ("FROM rust:1.97\n", TC_1971, Ok(())),
        ("from rust:1.97-bookworm as rust-builder\n", TC_1971, Ok(())),
        ("FROM rust:1.97-bookworm\n", "channel = '1.97.1'\n", Ok(())),
        (
            "FROM rust:1.96-bookworm AS rust-builder\n",
            TC_1971,
            Err("mineure"),
        ),
        ("FROM rust:1.97.0-bookworm\n", TC_1971, Err("patch")),
        ("FROM node:22-bookworm-slim\n", TC_1971, Err("aucune ligne")),
        (
            "# FROM rust:1.97-bookworm\nFROM debian:bookworm-slim\n",
            TC_1971,
            Err("aucune ligne"),
        ),
        (
            "FROM rust:1.97-bookworm AS a\nFROM rust:1.97-bookworm AS b\n",
            TC_1971,
            Err("2 lignes `FROM rust:`"),
        ),
        ("FROM rust:1-bookworm\n", TC_1971, Err("sans mineure")),
        ("FROM rust:latest\n", TC_1971, Err("sans mineure")),
        (
            "FROM rust:1.97-bookworm\n",
            "channel = \"stable\"\n",
            Err("non numérique"),
        ),
        (
            "FROM rust:1.97-bookworm\n",
            "[toolchain]\n# channel = \"1.97.1\"\n",
            Err("absent"),
        ),
        (
            "FROM rust:1.97-bookworm\n",
            "channel = \"1.97.1\"\nchannel = \"1.97.1\"\n",
            Err("2 lignes `channel`"),
        ),
    ];
    let mut erreurs = Vec::new();
    for (i, (dockerfile, toolchain, attendu)) in cas.iter().enumerate() {
        let rendu = rust_versions_accordees(dockerfile, toolchain);
        let juste = match (attendu, &rendu) {
            (Ok(()), Ok(_)) => true,
            (Err(fragment), Err(message)) => message.contains(fragment),
            _ => false,
        };
        if !juste {
            erreurs.push(format!(
                "cas {i} ({dockerfile:?} / {toolchain:?}) : attendu {attendu:?}, rendu {rendu:?}"
            ));
        }
    }
    assert!(
        erreurs.is_empty(),
        "G21 — {} cas faux :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
    // Positif : les versions rendues sont celles écrites, mineure et patch séparés.
    assert_eq!(
        rust_versions_accordees("FROM rust:1.97-bookworm\n", TC_1971),
        Ok((
            VersionRust {
                mineure: "1.97".into(),
                patch: None
            },
            VersionRust {
                mineure: "1.97".into(),
                patch: Some("1".into())
            },
        ))
    );
}

/// **G21** (#697, Story 31-3) — le `FROM rust:` du `Dockerfile` et le `channel` de
/// `rust-toolchain.toml` désignent la même chaîne d'outils.
///
/// Pourquoi : ce sont deux sources de vérité indépendantes. `rustup` lit
/// `rust-toolchain.toml` (CI, station) ; l'image part du `Dockerfile`. Un bump de l'un sans
/// l'autre ne fait rien rougir — l'image se bâtit sur une autre chaîne que la CI, ou
/// télécharge la bonne à chaque build. La règle est celle de [`rust_versions_accordees`].
///
/// **Positives adossées** : les deux fichiers sont lus et reconnus (`rust-builder`,
/// `[toolchain]`), et la fonction rend `Ok` avec une mineure extraite de chacun — un motif
/// qui ne trouverait rien rend un refus explicite, jamais un vert muet.
#[test]
fn le_dockerfile_et_rust_toolchain_designent_la_meme_chaine() {
    let dockerfile = lire("Dockerfile");
    let toolchain = lire("rust-toolchain.toml");
    assert!(dockerfile.contains("rust-builder"), "Dockerfile lu à vide");
    assert!(
        toolchain.contains("[toolchain]"),
        "rust-toolchain.toml lu à vide"
    );
    match rust_versions_accordees(&dockerfile, &toolchain) {
        Ok((docker, chaine)) => {
            assert!(
                !docker.mineure.is_empty() && docker.mineure == chaine.mineure,
                "G21 — versions extraites incohérentes : {docker:?} / {chaine:?}"
            );
        }
        Err(e) => panic!("G21 — Dockerfile et rust-toolchain.toml en désaccord : {e}"),
    }
}

/// **Fonction pure de G21, second volet** (C-31-2-3) — le registre des images de base
/// vaut Docker Hub par défaut. Les `FROM` du `Dockerfile` lisent `${REGISTRY}/…` : la
/// release (`release.yml`, qui ne passe pas l'argument) construit l'image publiée depuis
/// ce défaut, et seule la CI d'une PR sans secret le remplace par le miroir ECR.
///
/// Règle : exactement une ligne `ARG REGISTRY` non commentée (`ARG` sans égard à la
/// casse), de valeur `docker.io/library` mot pour mot, placée **avant** le premier `FROM`
/// (un `ARG` d'étape ne serait pas lu par les `FROM`, et le défaut ne s'appliquerait pas).
fn registre_par_defaut_docker_hub(dockerfile: &str) -> Result<(), String> {
    static ARG_REGISTRY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\s*ARG\s+REGISTRY\b").unwrap());
    static VALEUR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\s*ARG\s+REGISTRY=(\S*)\s*$").unwrap());
    static FROM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*FROM\s").unwrap());

    let ligne = ligne_unique(
        dockerfile,
        &ARG_REGISTRY,
        "Dockerfile",
        "`ARG REGISTRY`",
        "aucune ligne `ARG REGISTRY` non commentée",
    )?;
    let valeur = VALEUR
        .captures(ligne)
        .map(|c| c[1].to_string())
        .ok_or_else(|| format!("Dockerfile : `ARG REGISTRY` sans défaut lisible : « {ligne} »"))?;
    if valeur != "docker.io/library" {
        return Err(format!(
            "Dockerfile : défaut de `ARG REGISTRY` = `{valeur}`, attendu `docker.io/library`"
        ));
    }
    let position = |motif: &Regex| dockerfile.lines().position(|l| motif.is_match(l));
    match (position(&ARG_REGISTRY), position(&FROM)) {
        (Some(arg), Some(from)) if arg < from => Ok(()),
        (_, None) => Err("Dockerfile : aucun `FROM`".to_string()),
        _ => Err("Dockerfile : `ARG REGISTRY` après le premier `FROM`, attendu avant".to_string()),
    }
}

/// G21, second volet — cas de la fonction pure : l'accord et chaque branche de refus
/// (la sonde négative), reconnue à un fragment de son message.
#[test]
fn g21_le_registre_par_defaut_est_docker_hub() {
    let cas: [(&str, Result<(), &str>); 7] = [
        (
            "ARG REGISTRY=docker.io/library\nFROM ${REGISTRY}/rust:1.97-bookworm\n",
            Ok(()),
        ),
        (
            "ARG REGISTRY=public.ecr.aws/docker/library\nFROM ${REGISTRY}/rust:1.97\n",
            Err("attendu `docker.io/library`"),
        ),
        (
            "ARG REGISTRY\nFROM ${REGISTRY}/rust:1.97\n",
            Err("sans défaut"),
        ),
        (
            "FROM rust:1.97-bookworm\n",
            Err("aucune ligne `ARG REGISTRY`"),
        ),
        (
            "# ARG REGISTRY=docker.io/library\nFROM rust:1.97\n",
            Err("aucune ligne `ARG REGISTRY`"),
        ),
        (
            "ARG REGISTRY=docker.io/library\nARG REGISTRY=docker.io/library\nFROM x\n",
            Err("2 lignes"),
        ),
        (
            "FROM debian AS a\nARG REGISTRY=docker.io/library\nFROM ${REGISTRY}/rust:1.97\n",
            Err("après le premier `FROM`"),
        ),
    ];
    let mut erreurs = Vec::new();
    for (i, (dockerfile, attendu)) in cas.iter().enumerate() {
        let rendu = registre_par_defaut_docker_hub(dockerfile);
        let juste = match (attendu, &rendu) {
            (Ok(()), Ok(())) => true,
            (Err(fragment), Err(message)) => message.contains(fragment),
            _ => false,
        };
        if !juste {
            erreurs.push(format!(
                "cas {i} ({dockerfile:?}) : attendu {attendu:?}, rendu {rendu:?}"
            ));
        }
    }
    assert!(
        erreurs.is_empty(),
        "G21 (registre) — {} cas faux :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// **G21, second volet** (C-31-2-3) — le `Dockerfile` réel tire ses images de base de
/// Docker Hub par défaut, et `release.yml` ne remplace pas ce défaut : l'image publiée ne
/// part jamais du miroir des PR de fork.
#[test]
fn le_dockerfile_tire_de_docker_hub_par_defaut() {
    let dockerfile = lire("Dockerfile");
    assert!(dockerfile.contains("rust-builder"), "Dockerfile lu à vide");
    if let Err(e) = registre_par_defaut_docker_hub(&dockerfile) {
        panic!("G21 — registre des images de base : {e}");
    }
    let release = lire(".github/workflows/release.yml");
    assert!(
        release.contains("docker/build-push-action"),
        "release.yml lu à vide"
    );
    assert!(
        !release.contains("REGISTRY"),
        "G21 — release.yml nomme `REGISTRY` : l'image publiée doit partir du défaut du Dockerfile"
    );
}

/// **G22** (#503, revue de code P1 de la Story 31-1c, L-B4 et F-A2) — la sauvegarde
/// automatique dit vrai :
///
/// - le manuel d'administration dit qu'un échec est retenté **au bout d'une heure**,
///   sans la parenthèse « ou de l'intervalle, s'il est plus court » (aucune fréquence
///   admise n'est inférieure à une heure, C-31-1-91) ;
/// - il dit que le bandeau s'allume quand la dernière réussite date d'**au moins** deux
///   intervalles (`is_overdue` compare par `>=`), non de « plus de » deux ;
/// - le rappel permanent de l'écran (`admin-backup-auto-reminder`) dit le volume de
///   l'AC33 — le nombre conservé plus une dans `auto/`, plus une sauvegarde par import,
///   jamais purgée — dans les quatre langues (un marqueur par locale).
///
/// **Positives adossées** : la phrase de reprise et celle du bandeau sont trouvées ; la
/// clé existe dans chaque catalogue. **Angle mort écrit** : les marqueurs de/en/it
/// prouvent que la phrase du volume y est, pas la qualité de sa traduction ; **aucune**
/// garde ne tient le repli Svelte égal au fr-CH (angle mort écrit ; `i18n-un-repli-par-cle`
/// compare les sites entre eux, sur ses seuls préfixes ; #758). *(Corrigé par la Story
/// 32-7 : ce commentaire attribuait cette tenue à `i18n-un-repli-par-cle`, qui ne compare
/// pas au catalogue et dont les préfixes n'incluent pas `admin-backup-`.)*
#[test]
fn la_sauvegarde_automatique_dit_vrai() {
    let manuel = normaliser(&lire("docs/manual/fr/admin-manual.tex"));
    let mut erreurs = Vec::new();
    let negatives: [(&str, &str); 2] = [
        (
            r"retentée[^.]*plus court",
            "reprise « ou de l'intervalle, s'il est plus court » : cas inatteignable",
        ),
        (
            r"plus de deux intervalles",
            "« plus de deux intervalles » alors que le bandeau s'allume à l'égalité",
        ),
    ];
    for (re, quoi) in negatives {
        for m in Regex::new(re).unwrap().find_iter(&manuel) {
            erreurs.push(format!("admin-manual.tex — {quoi} : « {} »", m.as_str()));
        }
    }
    let positives = [
        r"retentée au bout d'une heure\.",
        r"au moins deux intervalles",
    ];
    for re in positives {
        if !Regex::new(re).unwrap().is_match(&manuel) {
            erreurs.push(format!("admin-manual.tex : « {re} » absent"));
        }
    }
    let marqueurs = [
        ("fr-CH", "jamais purgée"),
        ("de-CH", "nie gelöscht"),
        ("en-CH", "never purged"),
        ("it-CH", "mai eliminat"),
    ];
    for (locale, marqueur) in marqueurs {
        match catalogue(locale).get("admin-backup-auto-reminder") {
            Some(v) if v.contains(marqueur) => {}
            autre => erreurs.push(format!(
                "{locale} : admin-backup-auto-reminder ne dit pas « {marqueur} » ({autre:?})"
            )),
        }
    }
    assert!(
        erreurs.is_empty(),
        "G22 — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// **Fonction pure de G23** — le texte entre `% <nom>:debut` et `% <nom>:fin` d'un source
/// LaTeX **brut** (jamais normalisé : `normaliser` efface les sauts de ligne, et les
/// marqueurs avec eux). Erreur si un marqueur manque : sans elle, un bloc supprimé ferait
/// passer G23 (a) et (b) à vide.
fn bloc_marque<'a>(source: &'a str, nom: &str) -> Result<&'a str, String> {
    bloc_entre(source, &format!("% {nom}:debut"), &format!("% {nom}:fin"))
}

/// **Fonction pure de G27** — sœur de [`bloc_marque`] pour un source **Rust** brut : le
/// texte entre `// <nom>:debut` et `// <nom>:fin`, mêmes erreurs (absent, non fermé).
fn bloc_marque_rs<'a>(source: &'a str, nom: &str) -> Result<&'a str, String> {
    bloc_entre(source, &format!("// {nom}:debut"), &format!("// {nom}:fin"))
}

/// Corps commun de [`bloc_marque`] et de [`bloc_marque_rs`] : le texte entre deux
/// marqueurs, erreur nommant le marqueur manquant.
fn bloc_entre<'a>(source: &'a str, debut: &str, fin: &str) -> Result<&'a str, String> {
    let i = source.find(debut).ok_or(format!("bloc absent : {debut}"))? + debut.len();
    let j = source[i..]
        .find(fin)
        .ok_or(format!("bloc non fermé : {fin}"))?;
    Ok(&source[i..i + j])
}

/// Le contenu de chaque `\texttt{…}` d'un texte, `\_` rendu `_`.
fn textes_texttt(texte: &str) -> Vec<String> {
    Regex::new(r"\\texttt\{([^}]*)\}")
        .unwrap()
        .captures_iter(texte)
        .map(|c| c[1].replace("\\_", "_"))
        .collect()
}

/// **Fonction pure de G23 (b)** — le PREMIER `\texttt{…}` de chaque rangée d'un tableau,
/// rangées découpées sur `\\` (non sur les sauts de ligne du source : une rangée peut
/// s'étendre sur plusieurs lignes) ; une rangée sans `\texttt` n'ajoute rien (en-tête).
fn premiers_codes_des_rangees(bloc: &str) -> Vec<String> {
    bloc.split("\\\\")
        .filter_map(|rangee| textes_texttt(rangee).into_iter().next())
        .collect()
}

/// Le texte de la sous-section de `label` : de `\label{label}` à la prochaine
/// `\subsection` ou `\section`.
fn sous_section<'a>(source: &'a str, label: &str) -> Result<&'a str, String> {
    let marque = format!("\\label{{{label}}}");
    let i = source.find(&marque).ok_or(format!("{marque} absent"))? + marque.len();
    let reste = &source[i..];
    let j = Regex::new(r"\\(sub)?section\{")
        .unwrap()
        .find(reste)
        .map_or(reste.len(), |m| m.start());
    Ok(&reste[..j])
}

/// G23 — témoins des fonctions pures : un bloc absent ou non fermé est une erreur ; une
/// rangée qui cite une seconde portée n'ajoute que la première ; une rangée écrite sur
/// deux lignes de source, dont la seconde commence par une portée, n'en ajoute pas.
#[test]
fn g23_les_fonctions_pures() {
    assert!(bloc_marque("rien", "mcp-portees").is_err());
    assert!(bloc_marque("% mcp-portees:debut\nx", "mcp-portees").is_err());
    let bloc = bloc_marque(
        "a\n% mcp-portees:debut\n\\texttt{books:read} & x \\\\\n\\texttt{invoices:read} & sans \\texttt{contacts:read} \\\\\n\\texttt{documents:read} & sur deux\n\\texttt{contacts:read} lignes \\\\\n% mcp-portees:fin\n",
        "mcp-portees",
    )
    .unwrap();
    assert_eq!(
        premiers_codes_des_rangees(bloc),
        ["books:read", "invoices:read", "documents:read"]
    );
    assert_eq!(
        premiers_codes_des_rangees("Portée & Ce qu'elle ouvre \\\\ \\hline \\texttt{a} \\\\"),
        ["a"]
    );
    assert_eq!(textes_texttt("\\texttt{mcp\\_server}"), ["mcp_server"]);
    assert_eq!(
        sous_section("\\subsection{A}\\label{x} corps \\subsection{B}", "x").unwrap(),
        " corps "
    );
}

/// **G23** (#723, Story 32-7) — le serveur MCP dit vrai :
///
/// - (a) le bloc `% mcp-reseaux-defaut` du manuel d'administration liste **exactement**
///   `DEFAULT_ALLOWED_NETWORKS` (ensemble égal dans les deux sens), et `100.64.0.0/10`
///   paraît dans `sec:mcp-filtre` **hors** de ce bloc ;
/// - (b) le bloc `% mcp-portees` nomme exactement les cinq `McpScope::ALL`, dans cet
///   ordre — le premier `\texttt` de chaque rangée ;
/// - (c) dans les quatre catalogues, `mcp-server-guarantee-tailscale` contient
///   `100.64.0.0/10`, et `mcp-server-guarantee-proxy` contient `Traefik` et `Docker`.
///
/// Les blocs s'extraient du source **brut** (`lire`), jamais après `normaliser`.
/// **Angle mort écrit** : les phrases de portée du manuel et de l'écran sont tenues vraies
/// par la relecture du code, non par ce test (seul l'ordre des codes l'est).
#[test]
fn le_serveur_mcp_dit_vrai() {
    use kesh_db::entities::mcp_key::McpScope;
    use kesh_db::entities::mcp_server_settings::DEFAULT_ALLOWED_NETWORKS;

    let manuel = lire("docs/manual/fr/admin-manual.tex");
    let mut erreurs = Vec::new();

    match bloc_marque(&manuel, "mcp-reseaux-defaut") {
        Ok(bloc) => {
            let lus: std::collections::BTreeSet<String> = textes_texttt(bloc).into_iter().collect();
            let attendus: std::collections::BTreeSet<String> = DEFAULT_ALLOWED_NETWORKS
                .iter()
                .map(|s| s.to_string())
                .collect();
            if lus != attendus {
                erreurs.push(format!("(a) défauts du manuel {lus:?} ≠ code {attendus:?}"));
            }
            if bloc.contains("100.64.0.0/10") {
                erreurs.push("(a) 100.64.0.0/10 dans le bloc des défauts".to_string());
            }
        }
        Err(e) => erreurs.push(format!("(a) {e}")),
    }
    match sous_section(&manuel, "sec:mcp-filtre") {
        Ok(texte) => {
            let hors_bloc = match (
                texte.find("% mcp-reseaux-defaut:debut"),
                texte.find("% mcp-reseaux-defaut:fin"),
            ) {
                (Some(i), Some(j)) => format!("{}{}", &texte[..i], &texte[j..]),
                _ => texte.to_string(),
            };
            if !hors_bloc.contains("100.64.0.0/10") {
                erreurs.push("(a) 100.64.0.0/10 absent de sec:mcp-filtre hors du bloc".to_string());
            }
        }
        Err(e) => erreurs.push(format!("(a) {e}")),
    }

    match bloc_marque(&manuel, "mcp-portees") {
        Ok(bloc) => {
            let lus = premiers_codes_des_rangees(bloc);
            let attendus: Vec<String> = McpScope::ALL
                .iter()
                .map(|s| s.as_str().to_string())
                .collect();
            if lus != attendus {
                erreurs.push(format!(
                    "(b) portées du manuel {lus:?} ≠ McpScope::ALL {attendus:?}"
                ));
            }
        }
        Err(e) => erreurs.push(format!("(b) {e}")),
    }

    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let cat = catalogue(locale);
        match cat.get("mcp-server-guarantee-tailscale") {
            Some(v) if v.contains("100.64.0.0/10") => {}
            autre => erreurs.push(format!(
                "(c) {locale} : mcp-server-guarantee-tailscale sans 100.64.0.0/10 ({autre:?})"
            )),
        }
        match cat.get("mcp-server-guarantee-proxy") {
            Some(v) if v.contains("Traefik") && v.contains("Docker") => {}
            autre => erreurs.push(format!(
                "(c) {locale} : mcp-server-guarantee-proxy sans Traefik et Docker ({autre:?})"
            )),
        }
    }

    assert!(
        erreurs.is_empty(),
        "G23 — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

// ---------------------------------------------------------------------------
// G24 — la table des `reason` de l'écran de saisie égale l'ensemble fermé du serveur
// ---------------------------------------------------------------------------

/// La table TypeScript des libellés de `reason` (Story v016-2b, #816, AC-24).
const TABLE_DES_REASON: &str =
    "frontend/src/lib/features/bank-import/manual-statement-reason-label.ts";

/// Ouverture du seul objet de la table (forme imposée à la validation P4 de la fiche, P2).
const OUVERTURE_DES_REASON: &str = "export const MANUAL_STATEMENT_REASON_LABELS";

/// Les clés de la table : le bloc qui suit la **déclaration** — la ligne qui **commence** par
/// `OUVERTURE_DES_REASON`, non une mention dans un commentaire (revue de code P1, B4 = E4 =
/// A5) — jusqu'à la première ligne `};`. Chaque ligne non vide du bloc doit être une entrée
/// `clé: [` (clé `[A-Za-z0-9_]+`, citée ou non) : une ligne d'une autre forme (continuation,
/// commentaire) est une erreur, non une ligne ignorée. Erreur aussi si le bloc est
/// introuvable, non fermé, ou vide — jamais un ensemble vide muet.
fn cles_de_la_table_des_reason(source: &str) -> Result<Vec<String>, String> {
    cles_d_une_table(source, OUVERTURE_DES_REASON)
}

/// L'extracteur de G24, **paramétré par l'ouverture de la table** (Story tva1-3, C-3-27) :
/// les clés d'une table `clé: [ … ]` fermée par `};`, par l'extracteur unique
/// ([`entrees_d_une_table`]) avec le motif d'entrée de G24. G28 le réemploie pour les deux
/// tables de l'écran des réglages TVA, G32 pour les tables de libellés de l'écran *Codes TVA*
/// (Story tva1-1b, AC-2), sans le recopier. Ses témoins sont ceux de
/// `g24_l_extracteur_de_la_table_des_reason`, plus un témoin d'une autre ouverture.
fn cles_d_une_table(source: &str, ouverture: &str) -> Result<Vec<String>, String> {
    let entree = Regex::new(r"^'?([A-Za-z0-9_]+)'?\s*:\s*\[").expect("motif valide");
    Ok(entrees_d_une_table(source, ouverture, &entree, "};")?
        .into_iter()
        .map(|mut groupes| groupes.remove(0))
        .collect())
}

/// **L'extracteur unique des tables TypeScript gardées** (G24, G28 ; G31 et G32, Story
/// tva1-1b, AC-1 et AC-2) — paramétré par la **déclaration**, le **motif d'entrée** et la
/// **ligne de fermeture**. Le bloc part de la ligne qui **commence** par `ouverture` suivie
/// exactement de `:`, ` ` ou `=` (une mention en commentaire, ou une déclaration `…_V2`, n'est
/// pas la table : revue de code P1, B4 = E4 = A5, et P2, P7, de la v016-2b) et va jusqu'à la
/// première ligne qui commence par `fermeture`. Chaque ligne non vide du bloc doit
/// correspondre à `entree` ; les groupes de capture (1 et suivants) sont rendus, un absent
/// rendu vide. Une ligne d'une autre forme (continuation, commentaire) est une erreur, non une
/// ligne ignorée ; erreur aussi si le bloc est introuvable, non fermé, ou vide — jamais un
/// ensemble vide muet.
fn entrees_d_une_table(
    source: &str,
    ouverture: &str,
    entree: &Regex,
    fermeture: &str,
) -> Result<Vec<Vec<String>>, String> {
    let declaration =
        Regex::new(&format!(r"(?m)^{}[:= ]", regex::escape(ouverture))).expect("motif valide");
    let debut = declaration
        .find(source)
        .map(|m| m.start())
        .ok_or_else(|| format!("déclaration `{ouverture}` introuvable"))?;
    let bloc = &source[debut..];
    let fin = bloc
        .find(&format!("\n{fermeture}"))
        .ok_or_else(|| format!("fin de la table (`{fermeture}`) introuvable"))?;
    let mut entrees = Vec::new();
    for ligne in bloc[..fin].lines().skip(1).map(str::trim) {
        if ligne.is_empty() {
            continue;
        }
        match entree.captures(ligne) {
            Some(c) => entrees.push(
                (1..c.len())
                    .map(|i| c.get(i).map_or(String::new(), |m| m.as_str().to_string()))
                    .collect(),
            ),
            None => {
                return Err(format!(
                    "ligne de la table qui n'est pas une entrée : {ligne}"
                ));
            }
        }
    }
    if entrees.is_empty() {
        return Err(format!("table `{ouverture}` vide"));
    }
    Ok(entrees)
}

/// Une liste TypeScript **sur une ligne** (`export const NOM: T[] = [a, 'b'];`), de la même
/// famille que [`entrees_d_une_table`] et qui échoue aussi fort (Story tva1-1b, AC-1) : la
/// déclaration en début de ligne, la liste entière sur cette ligne, chaque élément un mot
/// `[A-Za-z0-9_]+`, cité ou non. Erreur si la liste est introuvable (absente, ou écrite sur
/// plusieurs lignes), vide, ou porte un élément d'une autre forme.
fn liste_sur_une_ligne(source: &str, ouverture: &str) -> Result<Vec<String>, String> {
    let motif = Regex::new(&format!(
        r"(?m)^{}[:= ][^\n]*?=\s*\[([^\]\n]*)\];[ \t]*$",
        regex::escape(ouverture)
    ))
    .expect("motif valide");
    let c = motif
        .captures(source)
        .ok_or_else(|| format!("liste `{ouverture}` introuvable sur une ligne"))?;
    let element = Regex::new(r"^'?([A-Za-z0-9_]+)'?$").expect("motif valide");
    let mut valeurs = Vec::new();
    for brut in c[1].split(',').map(str::trim).filter(|e| !e.is_empty()) {
        match element.captures(brut) {
            Some(m) => valeurs.push(m[1].to_string()),
            None => return Err(format!("élément de `{ouverture}` illisible : {brut}")),
        }
    }
    if valeurs.is_empty() {
        return Err(format!("liste `{ouverture}` vide"));
    }
    Ok(valeurs)
}

#[test]
fn g24_l_extracteur_de_la_table_des_reason() {
    // Témoin vert : une entrée par ligne, clé citée ou non.
    let ok = "x\nexport const MANUAL_STATEMENT_REASON_LABELS: Record<string, [string, string]> = {\n\trequired: ['required', 'a'],\n\t'too_long': ['too-long', 'b'],\n};\n";
    assert_eq!(
        cles_de_la_table_des_reason(ok),
        Ok(vec!["required".to_string(), "too_long".to_string()])
    );
    // Témoins rouges : bloc absent, non fermé, vide.
    assert!(cles_de_la_table_des_reason("const AUTRE = {};").is_err());
    assert!(
        cles_de_la_table_des_reason(
            "export const MANUAL_STATEMENT_REASON_LABELS = {\n\ta: ['a', 'b'],"
        )
        .is_err()
    );
    assert!(
        cles_de_la_table_des_reason("export const MANUAL_STATEMENT_REASON_LABELS = {\n};").is_err()
    );
    // Revue de code P1 (B4 = E4 = A5) — une mention de l'ouverture dans un commentaire, avant
    // la déclaration, n'est pas la table : l'extracteur part de la déclaration.
    let mention = "/**\n * `export const MANUAL_STATEMENT_REASON_LABELS = {` … `};`\n * piege: x\n */\nimport { a } from 'b';\nexport const MANUAL_STATEMENT_REASON_LABELS: R = {\n\trequired: ['required', 'a'],\n};\n";
    assert_eq!(
        cles_de_la_table_des_reason(mention),
        Ok(vec!["required".to_string()])
    );
    // Une clé hors `[a-z_]` est lue (elle rougira à l'égalité), une ligne de continuation
    // est une erreur, non une ligne ignorée.
    assert_eq!(
        cles_de_la_table_des_reason(
            "export const MANUAL_STATEMENT_REASON_LABELS = {\n\tTooLong2: ['x', 'y'],\n};"
        ),
        Ok(vec!["TooLong2".to_string()])
    );
    assert!(cles_de_la_table_des_reason(
        "export const MANUAL_STATEMENT_REASON_LABELS = {\n\trequired: [\n\t\t'required',\n\t],\n};"
    )
    .is_err());
    // Revue de code P2, P7 — une déclaration au nom prolongé, avant la vraie, n'est pas la table.
    let prolonge = "export const MANUAL_STATEMENT_REASON_LABELS_V2 = {\n\tautre: ['a', 'b'],\n};\nexport const MANUAL_STATEMENT_REASON_LABELS: R = {\n\trequired: ['required', 'a'],\n};\n";
    assert_eq!(
        cles_de_la_table_des_reason(prolonge),
        Ok(vec!["required".to_string()])
    );
}

/// **G24** (Story v016-2b, #816, AC-24, décision de l'orchestrateur à la validation P3,
/// R1) — la table des libellés de `reason` d'un refus `BANK_STATEMENT_INVALID`
/// (`MANUAL_STATEMENT_REASON_LABELS`) a exactement les clés de
/// `ManualStatementReason::ALL` mappé par `code()`, dans les deux sens : un `reason`
/// ajouté au serveur sans libellé, ou un libellé sans `reason`, rougit ici. Ce test
/// s'appuie sur l'exhaustivité non circulaire de `ALL` (C-v016-2-20, tests
/// `all_is_indexed_and_counted` et `all_covers_every_declared_variant` de `kesh-core`).
#[test]
fn g24_la_table_des_reason_egale_l_ensemble_ferme_du_serveur() {
    use kesh_core::bank_imports::manual::ManualStatementReason;
    use std::collections::BTreeSet;

    let source = lire(TABLE_DES_REASON);
    let cles =
        cles_de_la_table_des_reason(&source).unwrap_or_else(|e| panic!("{TABLE_DES_REASON} : {e}"));
    let table: BTreeSet<&str> = cles.iter().map(String::as_str).collect();
    assert_eq!(
        table.len(),
        cles.len(),
        "clé en double dans la table : {cles:?}"
    );
    let serveur: BTreeSet<&str> = ManualStatementReason::ALL
        .iter()
        .map(|r| r.code())
        .collect();
    let sans_libelle: Vec<_> = serveur.difference(&table).collect();
    let sans_reason: Vec<_> = table.difference(&serveur).collect();
    assert!(
        sans_libelle.is_empty() && sans_reason.is_empty(),
        "G24 — `reason` sans libellé : {sans_libelle:?} ; libellé sans `reason` : {sans_reason:?}"
    );
    assert_eq!(table.len(), ManualStatementReason::COUNT);
}

// ---------------------------------------------------------------------------
// G25 — l'axe analytique s'appelle « compte analytique » (Story 36-15, CR #1161)
// ---------------------------------------------------------------------------

/// L'ancien mot, par catalogue, et le terme arbitré que la valeur de `projects-title`
/// doit porter (arbitrage de Guy du 2026-11-16, option A). Le motif anglais est borné
/// par `\b` à droite seulement : « Projected schedule » (`dunning-example-heading`) n'est
/// pas atteint, un composé (« subproject », « Subprojects ») l'est (revue P1, E1-2).
const G25_CATALOGUES: [(&str, &str, &str); 4] = [
    ("fr-CH", r"(?i)projet", "comptes analytiques"),
    ("de-CH", r"(?i)projekt", "analytische konten"),
    ("it-CH", r"(?i)progett", "conti analitici"),
    ("en-CH", r"(?i)project(s|'s)?\b", "analytical accounts"),
];

/// Anti-test-muet du motif anglais de G25 (revue P1, E1-2).
#[test]
fn g25_le_motif_anglais_voit_les_composes_et_epargne_projected() {
    let en = Regex::new(G25_CATALOGUES[3].1).unwrap();
    for oui in [
        "Project",
        "projects",
        "Subproject",
        "subprojects",
        "the project's code",
    ] {
        assert!(en.is_match(oui), "{oui}");
    }
    for non in ["Projected schedule", "projection", "Analytical accounts"] {
        assert!(!en.is_match(non), "{non}");
    }
}

/// Les textes français lus en entier (manuels sans leurs commentaires LaTeX).
/// S'y ajoutent les pages françaises du site ([`SITE_FRANCAIS`]).
const G25_DOCUMENTS: [&str; 6] = [
    "docs/manual/fr/user-manual.tex",
    "docs/manual/fr/admin-manual.tex",
    "docs/manual/fr/marketing-brochure.tex",
    "docs/manual/fr/datasheet.tex",
    "docs/api-external.md",
    "README.md",
];

/// Les sources Rust dont les seuls **littéraux de chaîne** sont lus (hors modules de
/// test) : messages de refus de `/api/v1/projects`, libellés du PDF des rapports
/// (et de son module enfant, le formulaire de TVA : Story 83-2a), chacune avec le
/// nombre de littéraux au-dessus duquel elle n'est pas lue à vide (le module du
/// formulaire n'écrit aucun libellé : ses littéraux sont des gabarits de format).
const G25_SOURCES_RUST: [(&str, usize); 3] = [
    ("crates/kesh-api/src/routes/projects.rs", 10),
    ("crates/kesh-report/src/pdf.rs", 10),
    ("crates/kesh-report/src/pdf/vat_form.rs", 3),
];

/// Une exception de G25 : un « projet » au sens courant, **par extrait de texte** (comparé
/// sans égard à la casse), attaché à son seul fichier.
struct ExceptionG25 {
    fichier: &'static str,
    /// L'extrait, qui contient lui-même le « projet » qu'il excuse.
    extrait: &'static str,
    /// Le nombre **exact** de lignes du fichier qui portent l'extrait : une ligne de plus
    /// (une phrase analytique qui reprendrait l'extrait) ou de moins (extrait périmé) rougit.
    lignes: usize,
    /// `false` (cas général) : seul l'extrait est retiré de la ligne, et un autre
    /// « projet » de la même ligne reste un écart. `true` : la ligne entière est excusée —
    /// réservé à une ligne historique, qui cite d'anciens noms à dessein.
    ligne_entiere: bool,
    motif: &'static str,
}

/// Liste fermée des « projet » au sens courant (revue P1, B1-3 = E1-4 : l'exception
/// n'excuse plus que son extrait, sur un nombre de lignes fixé). Les numéros de ligne des
/// motifs ne sont qu'indicatifs (relevés au 2026-11-16).
const G25_EXCEPTIONS: [ExceptionG25; 19] = [
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "préfixe du projet",
        lignes: 1,
        ligne_entiere: false,
        motif: "préfixe Compose d'un réseau (:2087)",
    },
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "nom du projet",
        lignes: 1,
        ligne_entiere: false,
        motif: "préfixe Compose (sauvegarde)",
    },
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "nom de projet",
        lignes: 1,
        ligne_entiere: false,
        motif: "nom de projet Compose",
    },
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "<projet>",
        lignes: 4,
        ligne_entiere: false,
        motif: "préfixe Compose des volumes et réseaux (:1535, :2087, :2509, :2921)",
    },
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "configuration des projets",
        lignes: 1,
        ligne_entiere: false,
        motif: "sauvegarde de Container Manager (:2001)",
    },
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "projet compose",
        lignes: 1,
        ligne_entiere: false,
        motif: "projet Compose quelconque (:2167)",
    },
    ExceptionG25 {
        fichier: "docs/manual/fr/admin-manual.tex",
        extrait: "projets Docker",
        lignes: 1,
        ligne_entiere: false,
        motif: "autres projets Docker du NAS (:2198)",
    },
    ExceptionG25 {
        fichier: "README.md",
        extrait: "Structure du projet",
        lignes: 2,
        ligne_entiere: false,
        motif: "le dépôt (:30, :211)",
    },
    ExceptionG25 {
        fichier: "README.md",
        extrait: "structure-du-projet",
        lignes: 1,
        ligne_entiere: false,
        motif: "ancre de la table des matières (:30)",
    },
    ExceptionG25 {
        fichier: "website/about.html",
        extrait: "<h3>Projet</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/index.html",
        extrait: "<h3>Projet</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/installer.html",
        extrait: "<h3>Projet</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/issues.html",
        extrait: "<h3>Projet</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/roadmap.html",
        extrait: "<h3>Projet</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/en/about.html",
        extrait: "<h3>Project</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/en/index.html",
        extrait: "<h3>Project</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/en/install.html",
        extrait: "<h3>Project</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/en/issues.html",
        extrait: "<h3>Project</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
    ExceptionG25 {
        fichier: "website/en/roadmap.html",
        extrait: "<h3>Project</h3>",
        lignes: 1,
        ligne_entiere: false,
        motif: "titre du pied de page",
    },
];

/// **Fonction pure de G25** — les « projet » (`motif`, selon la langue) non excusés d'un document, et le nombre de
/// lignes que chaque exception a reconnues (même ordre que `exceptions`). Une ligne qui
/// porte l'extrait d'une exception de ce fichier compte pour elle ; si l'exception n'est
/// pas `ligne_entiere`, l'extrait est retiré de la ligne et le reste est relu.
fn g25_non_excuses(
    motif: &Regex,
    chemin: &str,
    texte: &str,
    exceptions: &[ExceptionG25],
) -> (Vec<String>, Vec<usize>) {
    let mut ecarts = Vec::new();
    let mut lignes_vues = vec![0usize; exceptions.len()];
    for (n, ligne) in lignes_ou(texte, motif) {
        let mut reste = ligne.to_lowercase();
        let mut entiere = false;
        for (k, e) in exceptions.iter().enumerate() {
            let extrait = e.extrait.to_lowercase();
            if e.fichier == chemin && ligne.to_lowercase().contains(&extrait) {
                lignes_vues[k] += 1;
                if e.ligne_entiere {
                    entiere = true;
                } else {
                    // Un seul exemplaire par ligne (revue P2, P2-1) : un second « nom du
                    // projet » sur la même ligne reste un écart.
                    reste = reste.replacen(&extrait, " ", 1);
                }
            }
        }
        if !entiere && motif.is_match(&reste) {
            ecarts.push(format!("{chemin}:{n} : {}", ligne.trim()));
        }
    }
    (ecarts, lignes_vues)
}

/// Anti-test-muet de [`g25_non_excuses`] (revue P1, B1-3 = E1-4) : l'extrait excuse son
/// seul « projet », non un autre de la même ligne ; une ligne entière n'est excusée que
/// pour une exception qui le dit ; le compte de lignes est rendu.
#[test]
fn g25_une_exception_n_excuse_que_son_extrait() {
    let fr = Regex::new(G25_CATALOGUES[0].1).unwrap();
    let ex = [
        ExceptionG25 {
            fichier: "f.tex",
            extrait: "nom du projet",
            lignes: 1,
            ligne_entiere: false,
            motif: "t",
        },
        ExceptionG25 {
            fichier: "f.tex",
            extrait: "historique par projet",
            lignes: 1,
            ligne_entiere: true,
            motif: "t",
        },
    ];
    let (ecarts, vues) = g25_non_excuses(&fr, "f.tex", "Le Nom du projet Compose.\n", &ex);
    assert!(ecarts.is_empty(), "{ecarts:?}");
    assert_eq!(vues, vec![1, 0]);
    // Un second « projet », analytique, sur la ligne excusée : rouge.
    let (ecarts, _) = g25_non_excuses(
        &fr,
        "f.tex",
        "Le nom du projet, et un projet analytique.\n",
        &ex,
    );
    assert_eq!(ecarts.len(), 1, "{ecarts:?}");
    // La ligne entière : excusée, autres « projet » compris.
    let (ecarts, vues) = g25_non_excuses(
        &fr,
        "f.tex",
        "Ligne historique par projet : projet, sous-projet.\n",
        &ex,
    );
    assert!(ecarts.is_empty(), "{ecarts:?}");
    assert_eq!(vues, vec![0, 1]);
    // Deux lignes portent l'extrait : le compte le dit (le test G25 rougit au-delà de 1).
    let (_, vues) = g25_non_excuses(
        &fr,
        "f.tex",
        "nom du projet\nnom du projet analytique\n",
        &ex,
    );
    assert_eq!(vues, vec![2, 0]);
    // Un autre fichier : l'exception ne vaut pas.
    let (ecarts, _) = g25_non_excuses(&fr, "g.tex", "nom du projet\n", &ex);
    assert_eq!(ecarts.len(), 1);
    // Revue P2 (P2-1) : l'extrait répété sur une même ligne n'excuse que son premier
    // exemplaire.
    let (ecarts, vues) = g25_non_excuses(&fr, "f.tex", "nom du projet, puis nom du projet\n", &ex);
    assert_eq!(ecarts.len(), 1, "{ecarts:?}");
    assert_eq!(vues, vec![1, 0]);
}

/// **Fonction pure de G25** — les littéraux de chaîne d'un source Rust, avec la ligne
/// (1-basée) où chacun s'ouvre. Lexème par lexème : les commentaires `//` (doc-comments
/// compris) et `/* … */` sont sautés **avant** d'apparier les guillemets, si bien qu'un
/// `/// renvoie "projet"` ne rend rien ; les caractères (`'"'`, `'\''`) sont sautés ; un
/// littéral continué par `\` en fin de ligne est rendu entier, échappements compris (le
/// texte brut du source, non sa valeur) ; les chaînes brutes `r"…"`, `r#"…"#` sont lues.
/// Angle mort : les commentaires de bloc imbriqués (`/* /* */ */`), absents des deux
/// fichiers lus.
fn litteraux_de_chaine(source: &str) -> Vec<(usize, String)> {
    let b = source.as_bytes();
    let mut out = Vec::new();
    let mut ligne = 1usize;
    let mut i = 0;
    let avance = |i: &mut usize, ligne: &mut usize| {
        if b[*i] == b'\n' {
            *ligne += 1;
        }
        *i += 1;
    };
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                    avance(&mut i, &mut ligne);
                }
                i += 2;
            }
            b'r' if (b.get(i + 1) == Some(&b'"') || b.get(i + 1) == Some(&b'#'))
                && debut_de_brute_possible(b, i) =>
            {
                let mut j = i + 1;
                let mut dieses = 0;
                while b.get(j) == Some(&b'#') {
                    dieses += 1;
                    j += 1;
                }
                if b.get(j) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let fermeture: Vec<u8> = std::iter::once(b'"')
                    .chain(std::iter::repeat_n(b'#', dieses))
                    .collect();
                let debut_ligne = ligne;
                i = j + 1;
                let debut = i;
                while i < b.len() && !b[i..].starts_with(&fermeture) {
                    avance(&mut i, &mut ligne);
                }
                out.push((debut_ligne, source[debut..i.min(b.len())].to_string()));
                i += fermeture.len();
            }
            b'"' => {
                let debut_ligne = ligne;
                i += 1;
                let debut = i;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                        if i >= b.len() {
                            break;
                        }
                    }
                    avance(&mut i, &mut ligne);
                }
                out.push((debut_ligne, source[debut..i.min(b.len())].to_string()));
                i += 1;
            }
            b'\'' => {
                // Un caractère (`'"'`, `'\''`, `'\\'`, `'\u{2013}'`) ; sinon une durée de vie.
                // Caractère échappé : sauter `'`, `\` ET l'octet échappé avant de chercher la
                // quote fermante — sinon `'\''` s'arrêtait sur la quote échappée (revue P1,
                // B1-1 = E1-1).
                if b.get(i + 1) == Some(&b'\\') {
                    i += 3;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                    i += 1;
                } else if let Some(c) = source[i + 1..].chars().next()
                    && source[i + 1 + c.len_utf8()..].starts_with('\'')
                {
                    i += c.len_utf8() + 2;
                } else {
                    i += 1;
                }
            }
            _ => avance(&mut i, &mut ligne),
        }
    }
    out
}

/// Anti-test-muet de [`litteraux_de_chaine`], sur des sources synthétiques qui
/// reprennent les formes présentes dans `routes/projects.rs` et `kesh-report/src/pdf.rs`.
#[test]
fn g25_l_extracteur_de_litteraux_de_chaine() {
    let projet = Regex::new(r"(?i)projet").unwrap();
    let avec = |source: &str| -> Vec<(usize, String)> {
        litteraux_de_chaine(source)
            .into_iter()
            .filter(|(_, t)| projet.is_match(t))
            .collect()
    };
    // Sonde positive : le message d'un refus.
    assert_eq!(
        avec("fn f() {\n    AppError::Validation(\"Le code du projet est requis.\".into())\n}\n"),
        vec![(2, "Le code du projet est requis.".to_string())]
    );
    // Sonde positive : un littéral continué par `\` (forme de `pdf.rs:603-604`), dont la
    // seconde ligne seule dit « projet », est rendu entier, à sa ligne d'ouverture.
    let continue_ =
        "let x = 1;\nlet m = \"balance_sheet PDF : … section \\\n    du projet (…)\";\n";
    let rendu = avec(continue_);
    assert_eq!(rendu.len(), 1, "{rendu:?}");
    assert_eq!(rendu[0].0, 2);
    assert!(
        rendu[0].1.starts_with("balance_sheet PDF") && rendu[0].1.ends_with("du projet (…)"),
        "{rendu:?}"
    );
    // Sonde positive : un échappement `\"` ne ferme pas le littéral.
    assert_eq!(
        avec("let s = \"un \\\"projet\\\" cité\";\n").len(),
        1,
        "échappement"
    );
    // Sondes positives : chaînes brutes (`r"…"`, `r#"…"#`), lues elles aussi.
    assert_eq!(avec("let s = r\"le projet\";\n").len(), 1, "r\"…\"");
    assert_eq!(avec("let s = r#\"le \"projet\"\"#;\n").len(), 1, "r#\"…\"#");
    // Sonde positive (revue P1, B1-1 = E1-1) : un `'\''` suivi d'un caractère `'"'` ne
    // décale pas l'appariement ; le « projet » qui suit est rendu, et lui seul.
    assert_eq!(
        avec("let v = ['\\'','\"']; let s = \"projet\";\n"),
        vec![(1, "projet".to_string())],
        "'\\'' suivi de '\"'"
    );
    assert_eq!(
        litteraux_de_chaine("let v = ['\\'','\"', '\\\\']; let s = \"projet\";\n"),
        vec![(1, "projet".to_string())]
    );
    // Sondes négatives : commentaires, doc-comments, doc-comment à guillemets (forme de
    // `pdf.rs:61`, `:885`), commentaire de bloc, caractères `'"'` et `'\''`, durées de vie.
    for neg in [
        "// projet\nfn f() {}\n",
        "/// projet\nfn f() {}\n",
        "//! le projet\n",
        "/// renvoie \"projet\"\nfn f() {}\n",
        "// Section vide : on note \"—\" pour le projet\nlet s = \"ok\";\n",
        "/* \"projet\" */ let s = \"ok\";\n",
        "let c = '\"'; // \"projet\"\nlet s = \"ok\";\n",
        "let c = '\\''; let s = \"ok\"; // projet\n",
        "fn f<'a>(x: &'a str) -> &'a str { x } // \"projet\"\n",
    ] {
        assert!(avec(neg).is_empty(), "sonde négative rendue : {neg:?}");
    }
    // Les littéraux sans « projet » sont rendus aussi, à leur ligne.
    let tous = litteraux_de_chaine("let a = \"x\";\n/* \n */\nlet b = \"y\";\n");
    assert_eq!(tous, vec![(1, "x".to_string()), (4, "y".to_string())]);
}

/// Les lignes d'un texte où un motif se rencontre, avec leur numéro (1-basé).
fn lignes_ou<'a>(texte: &'a str, motif: &Regex) -> Vec<(usize, &'a str)> {
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| motif.is_match(l))
        .map(|(n, l)| (n + 1, l))
        .collect()
}

/// **G25** (CR #1161, Story 36-15, AC-1, AC-7) — l'axe analytique s'appelle « compte
/// analytique » partout où l'utilisateur le lit : aucune occurrence de l'ancien mot, sans
/// égard à la casse,
/// - dans la **valeur** des quatre catalogues (le texte après le premier ` = `, les
///   lignes de continuation) et dans leurs commentaires `#` — les **clés**
///   (`nav-projects`, `projects-title`…) ne sont pas lues, ce sont des identifiants (D3) ;
///   aucune exception ;
/// - dans les trois manuels français (sans leurs commentaires LaTeX), `api-external.md`
///   et `README.md`, hors la liste fermée [`G25_EXCEPTIONS`] ;
/// - dans les **seuls littéraux de chaîne** de `routes/projects.rs` et
///   `kesh-report/src/pdf.rs`, hors modules de test ; les commentaires restent hors de la
///   garde (D6). Aucune exception.
///
/// Les en-têtes CSV `Projet;SousProjet` (`kesh-report/src/csv.rs`) et les textes internes
/// (`DbError`, `kesh-report/src/errors.rs`) ne sont pas lus (D5, D6).
#[test]
fn le_vocabulaire_analytique_est_compte_analytique() {
    let tete = Regex::new(r"^[a-zA-Z][\w-]* = ?(.*)$").unwrap();
    let mut ecarts: Vec<String> = Vec::new();

    // 1. Catalogues : valeur et commentaires ; preuve de lecture par `projects-title`.
    for (locale, motif, terme) in G25_CATALOGUES {
        let motif = Regex::new(motif).unwrap();
        let chemin = format!("crates/kesh-i18n/locales/{locale}/messages.ftl");
        let texte = lire(&chemin);
        for (n, ligne) in texte.lines().enumerate() {
            let lu = match tete.captures(ligne) {
                Some(c) => c.get(1).map_or("", |m| m.as_str()),
                None => ligne,
            };
            if motif.is_match(lu) {
                ecarts.push(format!("{chemin}:{} : {}", n + 1, ligne.trim()));
            }
        }
        let titre = catalogue(locale)
            .get("projects-title")
            .cloned()
            .unwrap_or_default();
        if !titre.to_lowercase().contains(terme) {
            ecarts.push(format!(
                "{chemin} : `projects-title = {titre}` ne porte pas « {terme} » (preuve de lecture)"
            ));
        }
    }

    // 2. Documents français puis anglais (#1943), exceptions par extrait attachées à leur
    // fichier.
    let projet = Regex::new(G25_CATALOGUES[0].1).unwrap();
    let project = Regex::new(G25_CATALOGUES[3].1).unwrap();
    let documents = G25_DOCUMENTS
        .iter()
        .chain(&SITE_FRANCAIS)
        .map(|c| (*c, &projet))
        .chain(TEXTES_ANGLAIS.iter().map(|c| (*c, &project)));
    let mut vues = vec![0usize; G25_EXCEPTIONS.len()];
    for (chemin, motif) in documents {
        let texte = lire_document(chemin);
        assert!(texte.len() > 1000, "G25 — {chemin} lu à vide");
        let (non_excuses, vues_ici) = g25_non_excuses(motif, chemin, &texte, &G25_EXCEPTIONS);
        ecarts.extend(non_excuses);
        for (v, ici) in vues.iter_mut().zip(vues_ici) {
            *v += ici;
        }
    }
    if !lire("docs/manual/fr/user-manual.tex").contains("Comptes analytiques") {
        ecarts.push(
            "docs/manual/fr/user-manual.tex ne nomme pas l'écran « Comptes analytiques » (preuve de lecture)"
                .to_string(),
        );
    }
    for (e, vu) in G25_EXCEPTIONS.iter().zip(&vues) {
        if *vu == 0 {
            ecarts.push(format!(
                "exception périmée : {} « {} » ({}) n'excuse plus aucune occurrence",
                e.fichier, e.extrait, e.motif
            ));
        } else if *vu != e.lignes {
            ecarts.push(format!(
                "exception {} « {} » ({}) : {vu} ligne(s) la portent, {} attendue(s)",
                e.fichier, e.extrait, e.motif, e.lignes
            ));
        }
    }

    // 3. Littéraux de chaîne des deux sources Rust, hors modules de test.
    for (chemin, plancher) in G25_SOURCES_RUST {
        let source = sans_modules_de_test(&lire(chemin));
        let litteraux = litteraux_de_chaine(&source);
        assert!(
            litteraux.len() > plancher,
            "G25 — {chemin} : littéraux lus à vide"
        );
        for (n, t) in litteraux {
            if projet.is_match(&t) {
                ecarts.push(format!("{chemin}:{n} (littéral, hors tests) : \"{t}\""));
            }
        }
    }

    assert!(
        ecarts.is_empty(),
        "G25 — {} occurrence(s) de l'ancien mot :\n  - {}",
        ecarts.len(),
        ecarts.join("\n  - ")
    );
}

/// **T4 (Story 49-4a, #1364, AC8 ; fix-1374, D11)** — le refus de capacité à la validation a
/// sa phrase dans les **quatre** catalogues, chacune avec ses quatre arguments (`$ligne`,
/// `$extrait`, `$besoin`, `$place`) : une traduction qui en perdrait un dirait un refus sans
/// la ligne à corriger. La phrase du rendu, neutre, n'en a **aucun** ; et les trois libellés
/// neufs du PDF (`invoice-pdf-page`, `invoice-pdf-carried-forward`,
/// `invoice-pdf-brought-forward`) sont présents, valeur attendue, dans chaque catalogue — non
/// par différence avec le français, puisque « Page » et « Übertrag » se répètent.
#[test]
fn le_refus_de_capacite_a_ses_deux_nombres_en_quatre_langues() {
    let libelles = [
        ("fr-CH", ["Page", "À reporter", "Report"]),
        ("de-CH", ["Seite", "Übertrag", "Übertrag"]),
        ("it-CH", ["Pagina", "Da riportare", "Riporto"]),
        ("en-CH", ["Page", "Carried forward", "Brought forward"]),
    ];
    fn lignes_de<'a>(catalogue: &'a str, cle: &str) -> Vec<&'a str> {
        let prefixe = format!("{cle} =");
        catalogue
            .lines()
            .filter(|l| l.starts_with(&prefixe))
            .collect()
    }
    for (locale, attendus) in libelles {
        let catalogue = lire(&format!("crates/kesh-i18n/locales/{locale}/messages.ftl"));
        let ligne_de = |cle: &str| lignes_de(&catalogue, cle);
        let lignes = ligne_de("error-invoice-lines-do-not-fit-pdf");
        assert_eq!(lignes.len(), 1, "{locale} : {lignes:?}");
        for variable in ["{ $ligne }", "{ $extrait }", "{ $besoin }", "{ $place }"] {
            assert!(
                lignes[0].contains(variable),
                "{locale} : {variable} absent de {}",
                lignes[0]
            );
        }
        let rendu = ligne_de("error-invoice-too-many-lines-for-pdf");
        assert_eq!(rendu.len(), 1, "{locale} : {rendu:?}");
        assert!(
            !rendu[0].contains("{ $"),
            "{locale} : argument dans {}",
            rendu[0]
        );
        for (cle, valeur) in [
            "invoice-pdf-page",
            "invoice-pdf-carried-forward",
            "invoice-pdf-brought-forward",
        ]
        .into_iter()
        .zip(attendus)
        {
            assert_eq!(
                ligne_de(cle),
                vec![format!("{cle} = {valeur}").as_str()],
                "{locale} : {cle}"
            );
        }
    }
}

/// Motif d'un chemin de station de développement d'un contributeur.
///
/// Assemblé à l'exécution, pour que ce fichier ne porte pas lui-même le motif
/// qu'il interdit (un `git grep` du motif sur le dépôt doit rendre zéro ligne).
fn motif_chemin_de_station() -> String {
    ["/ho", "me/b"].concat()
}

/// Chemins des fichiers versionnés (`git ls-files -z`), relatifs à la racine.
fn chemins_versionnes() -> Vec<String> {
    let sortie = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(racine())
        .output()
        .expect("git ls-files doit tourner pour cette garde");
    assert!(sortie.status.success(), "git ls-files a échoué");
    let liste = String::from_utf8(sortie.stdout).expect("chemins UTF-8");
    liste
        .split('\0')
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect()
}

/// Fichiers versionnés (`git ls-files`) dont le contenu porte `motif`.
fn fichiers_versionnes_portant(motif: &str) -> (usize, Vec<String>) {
    let motif = motif.as_bytes();
    let mut vus = 0;
    let mut fautifs = Vec::new();
    for chemin in &chemins_versionnes() {
        let Ok(octets) = std::fs::read(racine().join(chemin)) else {
            continue; // fichier supprimé du worktree, non encore commité
        };
        vus += 1;
        if octets.windows(motif.len()).any(|w| w == motif) {
            fautifs.push(chemin.to_string());
        }
    }
    (vus, fautifs)
}

/// Aucun fichier versionné ne cite un chemin de la station d'un contributeur :
/// un tel chemin ne dit rien à un autre lecteur et expose une installation
/// personnelle. Contrôle sur les octets, binaires et PDF compris.
#[test]
fn aucun_chemin_de_station_dans_les_fichiers_versionnes() {
    let motif = motif_chemin_de_station();
    // Sonde : le motif assemblé est bien celui qu'on croit.
    assert_eq!(motif.len(), 7, "motif mal assemblé : {motif}");
    let (vus, fautifs) = fichiers_versionnes_portant(&motif);
    // Sonde contre la garde muette : le parcours a bien lu le dépôt.
    assert!(vus > 1000, "seulement {vus} fichiers lus : parcours vide ?");
    assert!(
        fautifs.is_empty(),
        "{} fichier(s) versionné(s) citent un chemin de station ({motif}…) :\n  - {}",
        fautifs.len(),
        fautifs.join("\n  - ")
    );
}

// Aucun fichier généré ni vidage d'environnement dans les fichiers versionnés.
//
// Un `svelte-kit sync` lancé depuis un sous-dossier écrit un `.svelte-kit/` hors
// de `frontend/` ; son `ambient.d.ts` liste les noms des variables d'environnement
// de la station. Le `.gitignore` et le hook `pre-commit` y veillent ; cette garde
// rattrape `--no-verify` et les contributeurs sans hook.
//
// Liste close : les composants de chemin ci-dessous, et tout `.d.ts` qui déclare
// le module `$env/static/private`.
// ⚠️ Angle mort assumé : une liste de noms de variables dans un autre format que
// ce `.d.ts` (le hook en repère les plus courantes) ; l'historique Git.

/// Composants de chemin qui désignent une sortie générée.
const DOSSIERS_GENERES: [&str; 4] = [
    ".svelte-kit",
    "node_modules",
    "test-results",
    "playwright-report",
];

/// Vrai pour une cible cargo réelle : `target/` à la racine ou `crates/<x>/target/`.
/// Un dossier `target` ailleurs (route SvelteKit, par exemple) est légitime.
fn est_cible_cargo(composants: &[&str]) -> bool {
    matches!(
        composants,
        ["target", _, ..] | ["crates", _, "target", _, ..]
    )
}

/// Motif du module d'environnement privé de SvelteKit, assemblé à l'exécution
/// pour que ce fichier ne le porte pas lui-même.
fn motif_env_prive() -> String {
    ["$env/static/", "private"].concat()
}

/// Chemins qui passent par un dossier généré (un composant, jamais le dernier).
fn chemins_generes(chemins: &[String]) -> Vec<String> {
    chemins
        .iter()
        .filter(|c| {
            let composants: Vec<&str> = c.split('/').collect();
            composants[..composants.len() - 1]
                .iter()
                .any(|d| DOSSIERS_GENERES.contains(d))
                || est_cible_cargo(&composants)
        })
        .cloned()
        .collect()
}

/// Vrai si le texte déclare le module d'environnement privé.
fn declare_env_prive(texte: &str, motif: &str) -> bool {
    texte.contains(motif)
}

/// `.d.ts` dont le contenu déclare le module d'environnement privé. Les chemins
/// se résolvent depuis `base` ; une lecture échouée fait échouer le test.
fn d_ts_vidant_l_environnement_depuis(base: &std::path::Path, chemins: &[String]) -> Vec<String> {
    let motif = motif_env_prive();
    chemins
        .iter()
        .filter(|c| c.ends_with(".d.ts"))
        .filter(|c| {
            let texte = std::fs::read_to_string(base.join(c))
                .unwrap_or_else(|e| panic!("lecture de {c} impossible : {e}"));
            declare_env_prive(&texte, &motif)
        })
        .cloned()
        .collect()
}

/// `.d.ts` versionnés dont le contenu déclare le module d'environnement privé.
fn d_ts_vidant_l_environnement(chemins: &[String]) -> Vec<String> {
    d_ts_vidant_l_environnement_depuis(&racine(), chemins)
}

#[test]
fn aucun_fichier_genere_ni_vidage_d_environnement_versionne() {
    let chemins = chemins_versionnes();
    assert!(
        chemins.len() > 1000,
        "seulement {} chemins : parcours vide ?",
        chemins.len()
    );
    let generes = chemins_generes(&chemins);
    assert!(
        generes.is_empty(),
        "{} fichier(s) généré(s) versionné(s) (git rm --cached, puis relancer l'outil depuis frontend/) :\n  - {}",
        generes.len(),
        generes.join("\n  - ")
    );
    let vidages = d_ts_vidant_l_environnement(&chemins);
    assert!(
        vidages.is_empty(),
        "{} .d.ts versionné(s) déclarent le module d'environnement privé (vidage d'environnement) :\n  - {}",
        vidages.len(),
        vidages.join("\n  - ")
    );
}

/// Sonde positive : la détection rougit sur des chemins forgés, et épargne les
/// chemins légitimes qui contiennent seulement un nom voisin.
#[test]
fn la_garde_des_fichiers_generes_rougit_sur_un_chemin_forge() {
    let forges: Vec<String> = [
        "frontend/src/.svelte-kit/ambient.d.ts",
        ".svelte-kit/x",
        "target/debug/x",
        "crates/kesh-api/target/x",
        "frontend/node_modules/a/b.js",
        "test-results/r.json",
        "frontend/playwright-report/index.html",
    ]
    .iter()
    .map(|c| c.to_string())
    .collect();
    assert_eq!(chemins_generes(&forges).len(), forges.len());
    let sains: Vec<String> = [
        "frontend/src/routes/(app)/target/+page.svelte",
        "docs/target.md",
        "frontend/svelte-kit-notes.md",
        "frontend/tests/e2e/test-results.spec.ts",
    ]
    .iter()
    .map(|c| c.to_string())
    .collect();
    // `target` comme dossier de route est légitime : seules les cibles cargo
    // (racine, `crates/<x>/target/`) sont refusées.
    assert!(chemins_generes(&sains).is_empty());
    // Le contenu d'un `.d.ts` forgé est reconnu, un `.d.ts` ordinaire non.
    let motif = motif_env_prive();
    let forge = format!("declare module '{motif}' {{ export const A: string; }}");
    assert!(declare_env_prive(&forge, &motif));
    assert!(!declare_env_prive("export type X = string;", &motif));
    // Le motif d'environnement est bien assemblé.
    assert_eq!(motif_env_prive().len(), 19, "motif mal assemblé");
    // La fonction de détection elle-même, sur des fichiers forgés.
    // ⚠️ Angles morts assumés : un `.d.ts` suivi mais absent de la copie de travail fait
    // paniquer le test (voulu : lecture échouée = échec) ; le dossier temporaire de la
    // sonde n'est pas nettoyé si une assertion échoue avant sa suppression.
    let dossier = std::env::temp_dir().join(format!("kesh-garde-generes-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("création du dossier temporaire");
    std::fs::write(dossier.join("vide.d.ts"), &forge).expect("écriture du .d.ts forgé");
    std::fs::write(dossier.join("sain.d.ts"), "export type X = string;")
        .expect("écriture du .d.ts sain");
    let detectes = d_ts_vidant_l_environnement_depuis(
        &dossier,
        &["vide.d.ts".to_string(), "sain.d.ts".to_string()],
    );
    let _ = std::fs::remove_dir_all(&dossier);
    assert_eq!(detectes, vec!["vide.d.ts".to_string()]);
}

// G26 — aucun nom de logiciel ou d'entreprise tiers dans un fichier public
// (Story 66-3, #1802).
//
// Un texte public qui cite un logiciel ou une entreprise tiers, pour le comparer
// ou le juger, expose le projet à un conflit. La garde ne porte **aucun nom** :
// elle porte des empreintes SHA-256 de mots normalisés, et compare à elles celles
// des mots de chaque fichier versionné (contenu et chemin). Les noms eux-mêmes ne
// vivent que dans la fiche de la story, archive exclue de la garde.
//
// Ce que la garde lit : chaque ligne est découpée en mots aux caractères non
// alphanumériques (donc `_`, `-`, `/`, `.`, espace, y compris l'espace insécable)
// et à la transition minuscule vers majuscule (`UnNom` donne deux mots). Un mot est
// normalisé : marques combinantes retirées (un texte NFD est vu), minuscules,
// accents des lettres françaises retirés. Sont hachés chaque mot et chaque
// concaténation de deux ou trois mots consécutifs de la ligne.
//
// ⚠️ Angles morts assumés (chacun épinglé par une sonde) :
// - un nom coupé par un saut de ligne, ou réparti sur plus de trois mots ;
// - un nom précédé d'une lettre sans transition (`xnom`), suivi d'une lettre
//   (`nomien`) ou d'un chiffre collé (`nom2`) ;
// - un nom écrit en capitales avant une majuscule suivie de minuscules
//   (`NOMLike` : la seule coupure est minuscule vers majuscule) ;
// - une lettre accentuée hors des quinze de la table (`á`, `ì`, `ñ`, `œ`) : sans
//   effet sur les noms de la liste, qui n'en portent pas ;
// - un fichier non UTF-8 (PDF, images, archives) : compté et sauté (la lecture à perte donne un faux
//   positif sur un zip : essayée, écartée) ;
// - l'historique Git, qui n'est pas relu.
// Une empreinte ne cache pas un nom public : un dictionnaire la retrouve. La
// garde « ne nomme personne » au sens de la lecture, non de la cryptographie.

/// Empreintes SHA-256 (hexadécimal minuscule) des noms normalisés interdits, triées.
/// Dix-neuf entrées : les noms présents dans le dépôt à l'ouverture de la story et
/// quelques noms du marché, par prévoyance.
const EMPREINTES_DE_TIERS: [&str; 19] = [
    "05ca55d1fc6c1a1b432c3ff52b3f6ec9718eb7ee8a981530d16e273ad9ddd72d",
    "175144ba7727300741c47f7c881c12c1da553776a583e10c620cd4d24dc2d1ed",
    "1dd8cb03d5dc9395eb21d9988e104a1de25673a0fc52b9e65f43fecc29e01dfa",
    "282a6dc5066d47250160de1829201fd824b546dac7fda533fae70be624763a54",
    "320287689c1473ab6918501e7f4e65714f81b7016b8e0a3f553cbd0d9c085d17",
    "38179d55c27ead7a57153e2abf2c3ff21a7bd868fb9a1cf3899fcd4a9e839aca",
    "3aabed2fdda7ceef39fbc0a23b8a586d536973e32c27f462646a1daab496832c",
    "3ab9a8ca443ef1e9d5e8318c2d6684a5d96d517736cd85fe029b01d4e971689f",
    "404e91050d105f97f8785b94706814e4a6ead40fea25c0ecf9efefa6bea999f5",
    "58b4537b616e657203a685e86b79ab85c981615d4c0ad243608f457cbbe0de34",
    "696a25f5f1abf67d5376a8433c337b115736e5ad32806c36f3cef781fd482b19",
    "80da22bf26232eb13d5845b48307195e000292e7c2385cabda437e4e971bf1a5",
    "b493d48364afe44d11c0165cf470a4164d1e2609911ef998be868d46ade3de4e",
    "bb6ca6bdf0f59f7041d6c50e21b211dc1c96e231f3d3ff22d1d1af55efacc7b6",
    "ca2910ad7aadf0d67f1fca8ed74972aa1230c3e9b11fdc352dfaca0dc3f094d4",
    "cb2317426a5c336d2b0a044101bb5f53bcc1b5ca1630f486fb707b9b1f549cbe",
    "e234bc774281ee393090d629035eb2e92bc499af466d87c94c5fa940028c1174",
    "e421649c5da3921780bba9dfda119b39ea3b4d20f9186aa62f4dc5ed0d79f544",
    "fafdccbd1b97bd9045ac0be25388b3101e86c2005a13e84a4188db691aff12e9",
];

/// Préfixes de chemins exclus de la garde : archives de travail et cadre BMAD, dont
/// les fiches de story qui portent la liste des noms. `_bmad-output/planning-artifacts/`
/// n'est PAS exclu : le PRD et les spécifications sont des documents publics.
const EXCLUSIONS_G26: [&str; 3] = [
    "_bmad-output/implementation-artifacts/",
    "_bmad/",
    ".claude/",
];

/// Longueurs (en octets, après normalisation) des noms de la liste : seules les
/// concaténations de cette taille sont hachées, ce qui divise le coût du parcours
/// (profil `dev`, `sha2` non optimisé). ⚠️ À relever si un nom plus long entre dans
/// la liste : un nom hors bornes ne serait jamais vu.
const LONGUEUR_MIN_D_UN_NOM: usize = 4;
const LONGUEUR_MAX_D_UN_NOM: usize = 16;

/// Marques combinantes (U+0300 à U+036F) : un texte NFD les place après la lettre.
fn est_marque_combinante(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

/// Retire l'accent des lettres latines accentuées de l'usage français.
fn sans_accent(c: char) -> char {
    match c {
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'à' | 'â' | 'ä' => 'a',
        'ô' | 'ö' => 'o',
        'û' | 'ü' | 'ù' => 'u',
        'î' | 'ï' => 'i',
        'ç' => 'c',
        autre => autre,
    }
}

/// Normalise un mot : marques combinantes retirées, minuscules, accents retirés.
fn normaliser_mot_g26(mot: &str) -> String {
    mot.chars()
        .filter(|c| !est_marque_combinante(*c))
        .flat_map(char::to_lowercase)
        .map(sans_accent)
        .collect()
}

/// Mots d'une ligne, normalisés : coupure aux caractères non alphanumériques et à
/// la transition minuscule vers majuscule, lue sur le texte d'origine.
fn mots_g26(ligne: &str) -> Vec<String> {
    fn pousser(mots: &mut Vec<String>, courant: &mut String) {
        if !courant.is_empty() {
            let mot = normaliser_mot_g26(courant);
            if !mot.is_empty() {
                mots.push(mot);
            }
            courant.clear();
        }
    }
    let mut mots = Vec::new();
    let mut courant = String::new();
    let mut precedent: Option<char> = None;
    for c in ligne.chars() {
        if !(c.is_alphanumeric() || est_marque_combinante(c)) {
            pousser(&mut mots, &mut courant);
            precedent = None;
            continue;
        }
        if c.is_uppercase() && precedent.is_some_and(char::is_lowercase) {
            pousser(&mut mots, &mut courant);
        }
        courant.push(c);
        precedent = Some(c);
    }
    pousser(&mut mots, &mut courant);
    mots
}

/// Empreinte SHA-256 d'un texte, en hexadécimal minuscule.
fn empreinte_sha256(texte: &str) -> String {
    use std::fmt::Write;
    Sha256::digest(texte.as_bytes())
        .iter()
        .fold(String::with_capacity(64), |mut s, o| {
            let _ = write!(s, "{o:02x}");
            s
        })
}

/// Détecteur de noms de tiers par empreinte : il ne porte que des condensés, jamais
/// les noms.
///
/// Il retient les candidats déjà hachés sans résultat : un texte répète
/// l'essentiel de ses mots, et le hachage de chaque occurrence, en profil `dev`,
/// portait le parcours du dépôt à plus de vingt secondes.
struct Detecteur {
    empreintes: Vec<[u8; 32]>,
    sans_nom: std::collections::HashSet<String>,
}

impl Detecteur {
    fn new(empreintes: &[&str]) -> Self {
        Self {
            empreintes: decoder_empreintes(empreintes),
            sans_nom: std::collections::HashSet::new(),
        }
    }

    /// Vrai si le candidat (déjà normalisé, de longueur admise) a une empreinte de la liste.
    fn candidat_nomme_un_tiers(&mut self, candidat: &str) -> bool {
        if self.sans_nom.contains(candidat) {
            return false;
        }
        // Comparaison sur les octets du condensé, sans encodage hexadécimal.
        let condense = Sha256::digest(candidat.as_bytes());
        if self.empreintes.iter().any(|e| condense.as_slice() == e) {
            return true;
        }
        self.sans_nom.insert(candidat.to_string());
        false
    }

    /// Vrai si un mot, ou la concaténation de deux ou trois mots consécutifs, de
    /// `ligne` a une empreinte de la liste.
    fn ligne_nomme_un_tiers(&mut self, ligne: &str) -> bool {
        let mots = mots_g26(ligne);
        let mut tampon = String::new();
        for debut in 0..mots.len() {
            tampon.clear();
            for mot in &mots[debut..mots.len().min(debut + 3)] {
                tampon.push_str(mot);
                if tampon.len() > LONGUEUR_MAX_D_UN_NOM {
                    break;
                }
                if tampon.len() >= LONGUEUR_MIN_D_UN_NOM && self.candidat_nomme_un_tiers(&tampon) {
                    return true;
                }
            }
        }
        false
    }

    /// Numéros (à partir de 1) des lignes de `texte` qui portent un nom de la liste,
    /// précédés de `0` si le `chemin` en porte un.
    fn noms_dans(&mut self, chemin: &str, texte: &str) -> Vec<usize> {
        let mut hits = Vec::new();
        if self.ligne_nomme_un_tiers(chemin) {
            hits.push(0);
        }
        for (i, ligne) in texte.lines().enumerate() {
            if self.ligne_nomme_un_tiers(ligne) {
                hits.push(i + 1);
            }
        }
        hits
    }
}

/// Décode des empreintes hexadécimales (64 caractères) en octets.
fn decoder_empreintes(empreintes: &[&str]) -> Vec<[u8; 32]> {
    empreintes
        .iter()
        .map(|e| {
            let mut octets = [0u8; 32];
            for (i, o) in octets.iter_mut().enumerate() {
                *o = u8::from_str_radix(&e[2 * i..2 * i + 2], 16)
                    .unwrap_or_else(|_| panic!("empreinte non hexadécimale : {e}"));
            }
            octets
        })
        .collect()
}

/// Numéros (à partir de 1) des lignes de `texte` qui portent un nom de la liste,
/// précédés de `0` si le `chemin` en porte un. Fonction pure : la liste est un
/// paramètre, pour que les sondes plantent un mot neutre.
fn noms_de_tiers_dans(chemin: &str, texte: &str, empreintes: &[&str]) -> Vec<usize> {
    Detecteur::new(empreintes).noms_dans(chemin, texte)
}

/// Vrai si le chemin est exclu de la garde (préfixe de `EXCLUSIONS_G26`).
fn est_exclu_g26(chemin: &str) -> bool {
    EXCLUSIONS_G26.iter().any(|e| chemin.starts_with(e))
}

/// Contrôle des fichiers `(chemin, texte)` : renvoie le nombre de fichiers exclus
/// (vus puis sautés) et les hits `chemin:ligne` (ligne `0` : le chemin).
fn controler_g26(fichiers: &[(&str, &str)], empreintes: &[&str]) -> (usize, Vec<String>) {
    let mut detecteur = Detecteur::new(empreintes);
    let mut exclus = 0;
    let mut hits = Vec::new();
    for (chemin, texte) in fichiers {
        if est_exclu_g26(chemin) {
            exclus += 1;
            continue;
        }
        for ligne in detecteur.noms_dans(chemin, texte) {
            hits.push(format!("{chemin}:{ligne}"));
        }
    }
    (exclus, hits)
}

/// Empreintes calculées à la main, hors du code testé (`printf <mot> | sha256sum`),
/// de trois mots neutres.
const EMPREINTE_ZORGLUB: &str = "12188d7bd910657c39d6afd91a200e83b0cc093285825d8000cb2586590ebbdc";
const EMPREINTE_PEROU: &str = "087d07d92126baf820800b88d264343a0cc8f8e6889b4a57c5a4e32be53f80b1";
const EMPREINTE_ZORGLUBAPI: &str =
    "d2778fc61a05b318744aa90387d87f6da2488c638758670e0aaaece02fe4e6d7";

/// Sonde indépendante : un mot neutre planté sous toutes ses formes est vu, ses
/// faux amis ne le sont pas, les exclusions jouent. Les empreintes sont fixées en
/// dur : rien ne vient de la fonction testée.
#[test]
fn g26_la_sonde_voit_les_formes_et_epargne_les_faux_amis() {
    let empreintes = [EMPREINTE_ZORGLUB, EMPREINTE_PEROU, EMPREINTE_ZORGLUBAPI];
    let vus = |texte: &str| !noms_de_tiers_dans("a.txt", texte, &empreintes).is_empty();
    // Vus : casse, tiret, capitales, forme collée, transition, concaténations de
    // deux et de trois mots, accents, NFD, fin de ligne, espace insécable.
    for texte in [
        "Zorglub",
        "Anti-Zorglub",
        "ZORGLUB",
        "zorglub_api",
        "ZorglubLike",
        "ZorgLub",
        "Zorg Lub",
        "Zorgl Uba Pi",
        "Pérou",
        "PÉROU",
        "Pe\u{301}rou",
        "un texte qui finit par Zorglub",
        "Zorg\u{a0}Lub",
        "l'API de Zorglub.",
    ] {
        assert!(vus(texte), "non vu : {texte:?}");
    }
    // La suite de trois mots est vue par sa seule concaténation de trois.
    assert!(!vus("Zo Rgl Uba Pi"), "quatre mots : angle mort assumé");
    // Pas vus : mots entiers seulement, et angles morts assumés.
    for texte in [
        "zorglubien",
        "xzorglub",
        "Zorglub2",
        "ZORGLUBLike",
        "Zorg\nLub",
        "rien à signaler",
    ] {
        assert!(!vus(texte), "vu à tort : {texte:?}");
    }
    // Un nom dans un chemin : hit de ligne 0 ; le texte neutre n'en ajoute pas.
    assert_eq!(
        noms_de_tiers_dans("docs/zorglub-notes.md", "rien", &empreintes),
        vec![0]
    );
    // Numéros de ligne : seule la ligne fautive est rapportée.
    assert_eq!(
        noms_de_tiers_dans("a.txt", "un\ndeux Zorglub\ntrois", &empreintes),
        vec![2]
    );
    // Exclusions : ignorées (mais comptées) ; `planning-artifacts/` est lu.
    let (exclus, hits) = controler_g26(
        &[
            ("_bmad-output/implementation-artifacts/fiche.md", "Zorglub"),
            (".claude/skills/x.md", "Zorglub"),
            ("_bmad/cadre/x.md", "Zorglub"),
            ("_bmad-output/planning-artifacts/prd.md", "un\nZorglub"),
            ("docs/Zorglub.md", "rien"),
        ],
        &empreintes,
    );
    assert_eq!(exclus, 3);
    assert_eq!(
        hits,
        vec![
            "_bmad-output/planning-artifacts/prd.md:2".to_string(),
            "docs/Zorglub.md:0".to_string()
        ]
    );
}

/// Invariants directs de la vraie liste : dix-neuf empreintes hexadécimales de 64
/// caractères en minuscules, sans doublon, triées.
#[test]
fn g26_la_liste_d_empreintes_est_bien_formee() {
    assert_eq!(EMPREINTES_DE_TIERS.len(), 19);
    for e in EMPREINTES_DE_TIERS {
        assert_eq!(e.len(), 64, "longueur : {e}");
        assert!(
            e.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "hexadécimal minuscule attendu : {e}"
        );
    }
    let mut triee = EMPREINTES_DE_TIERS;
    triee.sort_unstable();
    assert_eq!(triee, EMPREINTES_DE_TIERS, "liste non triée");
    triee
        .windows(2)
        .for_each(|w| assert_ne!(w[0], w[1], "doublon"));
    // Les trois empreintes neutres des sondes sont calculées sans la fonction testée :
    // la fonction d'empreinte les retrouve (contrôle croisé).
    assert_eq!(empreinte_sha256("zorglub"), EMPREINTE_ZORGLUB);
    assert_eq!(empreinte_sha256("perou"), EMPREINTE_PEROU);
    assert_eq!(empreinte_sha256("zorglubapi"), EMPREINTE_ZORGLUBAPI);
}

/// Aucun fichier versionné, chemin compris, ne nomme un logiciel ou une entreprise
/// tiers (hors `EXCLUSIONS_G26`, sautées avant lecture). Un fichier non UTF-8 est compté et sauté.
#[test]
fn g26_aucun_nom_de_tiers_dans_les_fichiers_versionnes() {
    let debut = std::time::Instant::now();
    let mut vus = 0;
    let mut exclus = 0;
    let mut non_utf8 = 0;
    let mut hits = Vec::new();
    let mut detecteur = Detecteur::new(&EMPREINTES_DE_TIERS);
    for chemin in &chemins_versionnes() {
        // Les fichiers exclus se sautent avant toute lecture.
        if est_exclu_g26(chemin) {
            exclus += 1;
            continue;
        }
        let Ok(octets) = std::fs::read(racine().join(chemin)) else {
            continue; // fichier supprimé du worktree, non encore commité
        };
        vus += 1;
        // Un fichier non UTF-8 se contrôle par son seul chemin : lu à perte, un zip
        // d'exemples donne un faux positif (octets compressés).
        let texte = String::from_utf8(octets).unwrap_or_else(|_| {
            non_utf8 += 1;
            String::new()
        });
        for ligne in detecteur.noms_dans(chemin, &texte) {
            hits.push(format!("{chemin}:{ligne}"));
        }
    }
    eprintln!(
        "G26 : {vus} fichiers lus, {exclus} exclus (non lus), {non_utf8} non UTF-8, {:?}",
        debut.elapsed()
    );
    // Sondes contre la garde muette : le parcours a lu le dépôt, et des fichiers
    // exclus ont bien été vus et sautés.
    assert!(vus > 1000, "seulement {vus} fichiers lus : parcours vide ?");
    assert!(exclus > 0, "aucun fichier exclu vu : exclusions mortes ?");
    assert!(
        hits.is_empty(),
        "{} emplacement(s) nomment un logiciel ou une entreprise tiers (fichier:ligne, 0 = le chemin) :\n  - {}",
        hits.len(),
        hits.join("\n  - ")
    );
}

// ============================================================
// G27 — l'exemple chiffré des comptes miroirs (Epic 47, NFR-47-4)
// ============================================================

/// **Fonction pure de G27** — les montants d'un texte, **jetons entiers** de la forme
/// `-?\d+(?:['’]\d{3})*\.\d{2}`, apostrophes retirées et signe ignoré : `3'800.00` rend
/// `3800.00`, jamais `800.00` ; `1040.1` n'est pas un montant.
fn montants_jetons(texte: &str) -> std::collections::BTreeSet<String> {
    static JETON: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"-?\d+(?:['’]\d{3})*\.\d{2}").unwrap());
    JETON
        .find_iter(texte)
        .map(|m| m.as_str().trim_start_matches('-').replace(['\'', '’'], ""))
        .collect()
}

/// **Fonction pure de G27** — les montants de la liste du test (`bloc_rs`) absents du bloc
/// du manuel (`bloc_tex`), comparés en jetons entiers. Erreur si la liste a moins de
/// quatorze montants : un bloc vidé passerait à vide.
fn montants_absents_du_manuel(bloc_rs: &str, bloc_tex: &str) -> Result<Vec<String>, String> {
    let liste = montants_jetons(bloc_rs);
    if liste.len() < 14 {
        return Err(format!(
            "liste du test lue à {} montant(s), 14 au moins attendus",
            liste.len()
        ));
    }
    let manuel = montants_jetons(bloc_tex);
    Ok(liste.into_iter().filter(|m| !manuel.contains(m)).collect())
}

/// G27 — témoins des fonctions pures, sur textes fabriqués.
#[test]
fn g27_les_fonctions_pures() {
    // Blocs Rust : absent, non fermé, lu entre ses marqueurs.
    assert!(bloc_marque_rs("rien", "exemple-presentation").is_err());
    assert!(bloc_marque_rs("// exemple-presentation:debut\nx", "exemple-presentation").is_err());
    assert_eq!(
        bloc_marque_rs(
            "a\n// exemple-presentation:debut\nX\n// exemple-presentation:fin\nb",
            "exemple-presentation"
        )
        .unwrap(),
        "\nX\n"
    );
    // Le préfixe LaTeX n'ouvre pas un bloc Rust, ni l'inverse.
    assert!(bloc_marque_rs("% e:debut x % e:fin", "e").is_err());
    assert!(bloc_marque("// e:debut x // e:fin", "e").is_err());

    // Jetons entiers : 800.00 n'est pas lu dans 3'800.00 ; signe et apostrophes retirés.
    let j = montants_jetons("1040.1 : 3'800.00 ; $-$1’200.00 ; 50.00");
    assert_eq!(
        j.into_iter().collect::<Vec<_>>(),
        ["1200.00", "3800.00", "50.00"]
    );

    // La comparaison : liste trop courte en erreur ; un montant retiré du manuel rougit.
    let liste = r#"["13700.00", "11700.00", "3800.00", "1800.00", "9900.00", "8200.00", "1200.00",
        "800.00", "2000.00", "1750.00", "300.00", "250.00", "50.00", "1700.00"]"#;
    assert!(montants_absents_du_manuel(r#"["1.00"]"#, "1.00").is_err());
    let manuel_complet = "13'700.00 11'700.00 3'800.00 1'800.00 9'900.00 8'200.00 1'200.00 \
        800.00 2'000.00 1'750.00 300.00 250.00 50.00 1'700.00";
    assert_eq!(
        montants_absents_du_manuel(liste, manuel_complet).unwrap(),
        Vec::<String>::new()
    );
    // 800.00 retiré : 3'800.00 ne le couvre pas.
    let sans_800 = manuel_complet.replace(" 800.00", "");
    assert_eq!(
        montants_absents_du_manuel(liste, &sans_800).unwrap(),
        ["800.00"]
    );
}

/// **G27** (Epic 47, NFR-47-4 ; Story 47-4, AC-8) — l'exemple chiffré des comptes miroirs
/// du manuel utilisateur est celui que rejoue le test d'intégration de la 47-3 : chaque
/// montant d'`EXEMPLE_PRESENTATION` (`reports_e2e.rs`, bloc `// exemple-presentation`)
/// figure, comme jeton entier, dans le bloc `% exemple-presentation` du manuel. Les deux
/// sources sont lues **brutes** (`lire`), jamais normalisées.
#[test]
fn l_exemple_des_comptes_miroirs_du_manuel_est_celui_du_test() {
    let rs = lire("crates/kesh-api/tests/reports_e2e.rs");
    let tex = lire("docs/manual/fr/user-manual.tex");
    let bloc_rs = bloc_marque_rs(&rs, "exemple-presentation")
        .unwrap_or_else(|e| panic!("G27 — reports_e2e.rs : {e}"));
    let bloc_tex = bloc_marque(&tex, "exemple-presentation")
        .unwrap_or_else(|e| panic!("G27 — user-manual.tex : {e}"));
    let absents = montants_absents_du_manuel(bloc_rs, bloc_tex)
        .unwrap_or_else(|e| panic!("G27 — reports_e2e.rs : {e}"));
    assert!(
        absents.is_empty(),
        "G27 — montant(s) de l'exemple absent(s) du manuel : {absents:?}"
    );
}

/// Dossier des images de la vitrine (Story 77-33, D4) : publié par GitHub Pages avec
/// `website/`, cité par le README en chemin relatif.
const VITRINE: &str = "website/img/vitrine";
/// Poids maximal d'une image de la vitrine : 200 Ko, soit 200 × 1024 octets (D20 de l'epic).
const VITRINE_POIDS_MAX: u64 = 204_800;
/// Largeur maximale d'une image de la vitrine, en pixels.
const VITRINE_LARGEUR_MAX: u32 = 1600;

/// La largeur d'un PNG, lue **en octets** : signature de 8 octets, puis le premier bloc,
/// qui doit être `IHDR` de longueur 13, dont les 4 premiers octets de données sont la
/// largeur en gros-boutiste. Aucune dépendance, aucune supposition sur UTF-8.
fn largeur_png(octets: &[u8]) -> Result<u32, String> {
    const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if octets.len() < 24 || octets[..8] != SIGNATURE {
        return Err("signature PNG absente".into());
    }
    if octets[8..12] != [0, 0, 0, 13] || &octets[12..16] != b"IHDR" {
        return Err("premier bloc autre que IHDR".into());
    }
    Ok(u32::from_be_bytes([
        octets[16], octets[17], octets[18], octets[19],
    ]))
}

/// Les noms des images de la vitrine que cite un texte, sous ses deux formes :
/// `![…](website/img/vitrine/x.png)` et `src="website/img/vitrine/x.png"`. Triés, sans
/// doublon.
fn images_de_la_vitrine_citees(texte: &str) -> Vec<String> {
    let re = Regex::new(r#"(?:\]\(|src=")website/img/vitrine/([^)"\s]+)"#).unwrap();
    let mut noms: Vec<String> = re.captures_iter(texte).map(|c| c[1].to_string()).collect();
    noms.sort();
    noms.dedup();
    noms
}

/// **G30** (#1507, Story 77-33) — la vitrine du README tient : (a) chaque image citée
/// existe dans `website/img/vitrine/` ; (b) chaque image du dossier est citée ; (c)
/// chacune est un PNG (signature, `IHDR`) de [`VITRINE_POIDS_MAX`] octets et
/// [`VITRINE_LARGEUR_MAX`] pixels de large au plus ; (d) le README n'a plus de
/// « Feuille de route ». Positif de lecture : le dossier existe (sinon panique, jamais un
/// `read_dir().ok()`), il n'est pas vide, et le README cite au moins trois images.
#[test]
fn la_vitrine_du_readme() {
    let readme = lire("README.md");
    let dossier = racine().join(VITRINE);
    let mut presentes: Vec<String> = std::fs::read_dir(&dossier)
        .unwrap_or_else(|e| panic!("G30 — {} illisible : {e}", dossier.display()))
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    presentes.sort();
    assert!(!presentes.is_empty(), "G30 — {VITRINE} est vide");
    let citees = images_de_la_vitrine_citees(&readme);
    assert!(
        citees.len() >= 3,
        "G30 — le README cite {} image(s) de la vitrine, 3 attendues au moins : {citees:?}",
        citees.len()
    );

    let mut erreurs = Vec::new();
    for nom in &citees {
        if !presentes.contains(nom) {
            erreurs.push(format!("(a) image citée absente de {VITRINE} : {nom}"));
        }
    }
    for nom in &presentes {
        if !citees.contains(nom) {
            erreurs.push(format!("(b) image de {VITRINE} citée nulle part : {nom}"));
        }
        let chemin = dossier.join(nom);
        let octets = std::fs::read(&chemin)
            .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()));
        if octets.len() as u64 > VITRINE_POIDS_MAX {
            erreurs.push(format!(
                "(c) {nom} : {} octets, {VITRINE_POIDS_MAX} au plus",
                octets.len()
            ));
        }
        match largeur_png(&octets) {
            Ok(l) if l > VITRINE_LARGEUR_MAX => erreurs.push(format!(
                "(c) {nom} : {l} px de large, {VITRINE_LARGEUR_MAX} au plus"
            )),
            Ok(_) => {}
            Err(e) => erreurs.push(format!("(c) {nom} : {e}")),
        }
    }
    let feuille =
        Regex::new(r"(?im)^#+\s*(feuille de route|roadmap)\b|\(#(feuille-de-route|roadmap)\)")
            .unwrap();
    if feuille.is_match(&readme) {
        erreurs.push("(d) le README a encore une « Feuille de route » (ou « Roadmap »)".into());
    }
    assert!(
        erreurs.is_empty(),
        "G30 — {} écart(s) :\n  - {}",
        erreurs.len(),
        erreurs.join("\n  - ")
    );
}

/// Témoins de G30 : la largeur se lit sur un en-tête PNG minimal ; une signature ou un
/// premier bloc faux est refusé ; les deux formes de citation sont extraites.
#[test]
fn la_vitrine_temoins() {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&1601u32.to_be_bytes());
    png.extend_from_slice(&[0; 9]);
    assert_eq!(largeur_png(&png), Ok(1601));
    let mut faux = png.clone();
    faux[1] = b'X';
    assert!(largeur_png(&faux).is_err(), "signature fausse acceptée");
    let mut sans_ihdr = png.clone();
    sans_ihdr[12] = b'X';
    assert!(largeur_png(&sans_ihdr).is_err(), "IHDR faux accepté");
    assert!(largeur_png(b"GIF89a").is_err(), "fichier court accepté");
    let texte = "![a](website/img/vitrine/a.png) <img src=\"website/img/vitrine/b.png\" width=\"600\"> \
        ![a bis](website/img/vitrine/a.png) ![autre](docs/x.png)";
    assert_eq!(images_de_la_vitrine_citees(texte), ["a.png", "b.png"]);
}

// ---------------------------------------------------------------------------
// G29 — les manuels coupés en chapitres (story 77-0, #1507)
// ---------------------------------------------------------------------------
//
// Le manuel utilisateur et le manuel d'administration sont des fichiers maîtres qui
// portent une ligne `\input{chapitres/<manuel>/<nom>}` par chapitre ; la liste fermée des
// chapitres est `docs/manual/chapitres.txt`. G29 lit les maîtres et les chapitres **bruts**
// (lecture directe, non `lire()`, qui assemble). Elle est indépendante de toute référence
// git ; la preuve d'identité du texte et du PDF est `scripts/manuel-identite.sh`, qui ne
// tourne pas en CI.
//
// Angles morts assumés : un `\input` imbriqué dans un chapitre n'est pas suivi ; (f) a pour
// unité le fichier — une lecture brute ajoutée dans un fichier déjà autorisé n'est pas
// vue, ni un chemin assemblé sans aucun des jetons (`["docs", "manual"].join("/")`) ; le
// filet est l'ensemble des positifs de lecture dérivés de la liste (`manuels_fr()`, G4-ter,
// les lecteurs de `configuration_transmise`, `audit_route_registry`, `mcp_matrice_manuel`
// et `vat_rates.rs`), qui rougissent quand un lecteur lit à vide. Un `.tex` égaré dans
// `chapitres/` hors des deux dossiers de manuel, ou dans un sous-dossier de l'un d'eux, n'est
// vu par aucune clause (règle des cas rares : il n'entre dans aucun PDF ; écrit au README).

use std::collections::{BTreeMap, BTreeSet};

static G29_SECTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\\section\{").unwrap());
static G29_SUBSECTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\\subsection\{").unwrap());
static G29_CONFLIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(<<<<<<<|=======|>>>>>>>)").unwrap());
static G29_JETONS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"user-manual|admin-manual|docs/manual|manual/fr|\.tex\b").unwrap()
});

/// (f) — liste fermée des fichiers, hors `docs/`, `_bmad-output/` et `.tex`, qui nomment
/// un chemin de manuel ; chacun avec sa justification. `textes_coherents.rs`, fichier de
/// la garde, est hors balayage.
const G29_LECTEURS_AUTORISES: &[(&str, &str)] = &[
    (
        "crates/kesh-api/tests/common/manuel.rs",
        "porte l'assemblage (`texte_manuel_assemble`) et la lecture de la liste",
    ),
    (
        "crates/kesh-api/tests/configuration_transmise.rs",
        "lit le manuel d'administration par `lire_assemble`, et son corpus lit maîtres et chapitres",
    ),
    (
        "crates/kesh-api/tests/audit_route_registry.rs",
        "lit le manuel d'administration assemblé (`le_manuel_dit_le_compte_du_registre`)",
    ),
    (
        "crates/kesh-api/tests/mcp_matrice_manuel.rs",
        "lit le manuel d'administration assemblé (matrice du serveur MCP)",
    ),
    (
        "crates/kesh-db/src/repositories/vat_rates.rs",
        "autre crate : lit les chapitres directement (marche récursive), minimum dérivé de la liste",
    ),
    (
        "scripts/synology/recette.sh",
        "sa fonction `listing` lit le manuel d'administration assemblé par `manuel-decoupe.py`",
    ),
    (
        "scripts/langage-clair.py",
        "mesure un fichier de chapitre ; refuse un maître (code 2)",
    ),
    (
        "scripts/manuel-decoupe.py",
        "coupe, assemble et recoupe les manuels",
    ),
    (
        "scripts/manuel-identite.sh",
        "preuve d'identité (texte assemblé, PDF)",
    ),
    (
        "scripts/tests/manuel-identite.test.sh",
        "test du script de preuve, sur un dépôt fabriqué",
    ),
    (
        "scripts/tests/manuel-decoupe.test.sh",
        "test du script de coupe, sur un dossier fabriqué",
    ),
    (
        "scripts/tests/langage-clair.test.sh",
        "test de `langage-clair.py` sur des chapitres fabriqués",
    ),
    (
        ".gitignore",
        "écarte les artefacts de compilation des manuels : ne lit rien",
    ),
    (
        "README.md",
        "liens vers les PDF des manuels : aucune lecture",
    ),
    (
        "CLAUDE.md",
        "cite en texte les chemins des manuels dans ses règles, sans rien lire ; une story qui le modifie (77-33) n'y ajoute aucune lecture",
    ),
    (
        "scripts/tests/ci-seuls-artefacts.test.sh",
        "chemin fictif `docs/manual/fr/x.tex`, sans lecture",
    ),
    (
        "frontend/src/lib/features/reconciliation/conseils-de-rapprochement-i18n.test.ts",
        "test vitest, hors de portée de `lire()` : lit un fichier de chapitre pour y trouver le titre de la section que douze messages citent ; un fichier renommé ou un titre changé le fait échouer",
    ),
];

/// Une ligne de commentaire LaTeX (premier caractère non blanc `%`).
fn g29_commentaire_tex(ligne: &str) -> bool {
    ligne.trim_start().starts_with('%')
}

/// **Fonction pure de G29** — (a), (b), (d), (d bis), (h), (i) sur un maître **brut** :
/// `fichiers`, les noms (sans `.tex`) des fichiers de `chapitres/<manuel>/` ; `liste`, les
/// noms de la liste fermée pour ce manuel, dans l'ordre.
fn g29_controler_maitre(
    manuel: &str,
    maitre: &str,
    fichiers: &BTreeSet<String>,
    liste: &[String],
) -> Vec<String> {
    let mut erreurs = Vec::new();
    let prefixe = format!("chapitres/{manuel}/");
    // Fins de ligne Unix seulement, comme la liste : un `\r` ferait diverger la découpe en
    // lignes (`lines()` le retire, l'assembleur ne reconnaît pas un `\input` en CRLF).
    if maitre.contains('\r') {
        erreurs.push(format!(
            "(d bis) maître {manuel} : retour chariot (\\r) — le maître s'écrit en fins de ligne Unix"
        ));
    }
    let lignes: Vec<&str> = maitre.lines().collect();
    let mut cites: Vec<String> = Vec::new();
    let (mut premiere, mut derniere) = (None, None);
    for (i, ligne) in lignes.iter().enumerate() {
        let n = i + 1;
        if G29_CONFLIT.is_match(ligne) {
            erreurs.push(format!(
                "(h) maître {manuel}, ligne {n} : marqueur de conflit"
            ));
        }
        if g29_commentaire_tex(ligne) {
            continue;
        }
        if G29_SECTION.is_match(ligne) || G29_SUBSECTION.is_match(ligne) {
            erreurs.push(format!(
                "(d) maître {manuel}, ligne {n} : un \\section ou \\subsection au maître — le texte vit dans un fichier de chapitre"
            ));
        }
        if ligne.trim_start().starts_with("\\input") {
            premiere.get_or_insert(i);
            derniere = Some(i);
            match manuel::ligne_input(ligne).and_then(|p| p.strip_prefix(prefixe.as_str())) {
                Some(nom) if !nom.contains('/') => {
                    if !fichiers.contains(nom) {
                        erreurs.push(format!(
                            "(a) maître {manuel}, ligne {n} : \\input d'un fichier absent ({prefixe}{nom}.tex)"
                        ));
                    }
                    cites.push(nom.to_string());
                }
                _ => erreurs.push(format!(
                    "(a) maître {manuel}, ligne {n} : « {ligne} » n'est pas de la forme \\input{{{prefixe}<nom>}}"
                )),
            }
        }
    }
    match (premiere, derniere) {
        (Some(p), Some(d)) => {
            // La queue du maître commence au premier `\clearpage` seul sur sa ligne après le
            // dernier `\input` : de la première ligne `\input` jusqu'à lui, rien que des
            // `\input`, des lignes vides ou de commentaire (revue P1, M1 : du texte placé
            // après le dernier `\input` n'était pas vu).
            let queue = lignes
                .iter()
                .enumerate()
                .skip(d + 1)
                .find(|(_, l)| l.trim_end() == "\\clearpage")
                .map(|(i, _)| i);
            if queue.is_none() {
                erreurs.push(format!(
                    "(d bis) maître {manuel} : aucun \\clearpage après le dernier \\input — la fin du document doit commencer par \\clearpage"
                ));
            }
            let fin = queue.unwrap_or(lignes.len());
            for (i, ligne) in lignes.iter().enumerate().take(fin).skip(p) {
                if !(ligne.trim().is_empty()
                    || g29_commentaire_tex(ligne)
                    || manuel::ligne_input(ligne).is_some())
                {
                    erreurs.push(format!(
                        "(d bis) maître {manuel}, ligne {} : du texte entre les \\input ou avant le \\clearpage de fin — il appartient à un chapitre",
                        i + 1
                    ));
                }
            }
        }
        _ => erreurs.push(format!(
            "(a) maître {manuel} : aucune ligne \\input — manuel non coupé"
        )),
    }
    for f in fichiers {
        let fois = cites.iter().filter(|c| *c == f).count();
        if fois != 1 {
            erreurs.push(format!(
                "(b) {prefixe}{f}.tex cité par {fois} ligne(s) \\input du maître, une attendue"
            ));
        }
    }
    if cites != liste {
        erreurs.push(format!(
            "(i) maître {manuel} : l'ordre des \\input ({cites:?}) n'est pas celui de docs/manual/chapitres.txt ({liste:?})"
        ));
    }
    erreurs
}

/// **Fonction pure de G29** — (c), (d ter) et (h) sur un fichier de chapitre brut : non vide, un
/// seul `\section` (`^\s*\\section\{`, hors commentaires) qui porte un `\label{sec:…}` sur sa ligne
/// ou la suivante, aucun marqueur de conflit.
fn g29_controler_chapitre(nom: &str, texte: &str) -> Vec<String> {
    let mut erreurs = Vec::new();
    if texte.trim().is_empty() {
        erreurs.push(format!("(c) {nom} : fichier vide"));
    }
    let sections = texte
        .lines()
        .filter(|l| !g29_commentaire_tex(l) && G29_SECTION.is_match(l))
        .count();
    if sections != 1 {
        erreurs.push(format!(
            "(c) {nom} : {sections} \\section — un fichier de chapitre en porte un et un seul"
        ));
    }
    // (d ter) le premier `\section` porte un `\label{sec:…}` sur sa ligne ou sur la suivante.
    let lignes: Vec<&str> = texte.lines().collect();
    if let Some(i) = lignes
        .iter()
        .position(|l| !g29_commentaire_tex(l) && G29_SECTION.is_match(l))
    {
        let etiquette = |l: &str| {
            !g29_commentaire_tex(l)
                && regex::Regex::new(r"^[^%]*\\label\{sec:")
                    .expect("regex valide")
                    .is_match(l)
        };
        let suivante = lignes.get(i + 1).copied().unwrap_or("");
        if !etiquette(lignes[i]) && !etiquette(suivante) {
            erreurs.push(format!(
                "(d ter) {nom} : le \\section n'a pas de \\label sur sa ligne ni sur la suivante"
            ));
        }
    }
    for (i, ligne) in texte.lines().enumerate() {
        if G29_CONFLIT.is_match(ligne) {
            erreurs.push(format!("(h) {nom}, ligne {} : marqueur de conflit", i + 1));
        }
    }
    erreurs
}

/// **Fonction pure de G29** — (g) : la liste et les fichiers concordent. `fichiers` donne,
/// par manuel, les noms (sans `.tex`) présents dans `chapitres/<manuel>/`.
fn g29_controler_liste(texte: &str, fichiers: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let (entrees, mut erreurs) = manuel::analyser_liste(texte);
    for (m, nom) in &entrees {
        if !fichiers.get(m).is_some_and(|f| f.contains(nom)) {
            erreurs.push(format!(
                "(g) la ligne `{m}/{nom}` de docs/manual/chapitres.txt n'a pas de fichier : retirer la ligne, ou créer le fichier docs/manual/fr/chapitres/{m}/{nom}.tex"
            ));
        }
    }
    for (m, noms) in fichiers {
        for nom in noms {
            if !entrees.iter().any(|(em, en)| em == m && en == nom) {
                erreurs.push(format!(
                    "(g) docs/manual/fr/chapitres/{m}/{nom}.tex n'est pas dans la liste : ajouter la ligne `{m}/{nom}` à docs/manual/chapitres.txt"
                ));
            }
        }
    }
    erreurs
}

/// (f) — le fichier est-il balayé ? Tout `git ls-files`, hors `docs/`, `_bmad-output/`, les
/// `.tex` eux-mêmes et le fichier de cette garde.
fn g29_dans_le_balayage(chemin: &str) -> bool {
    !chemin.starts_with("docs/")
        && !chemin.starts_with("_bmad-output/")
        && !chemin.ends_with(".tex")
        && chemin != "crates/kesh-api/tests/textes_coherents.rs"
}

/// **Fonction pure de G29** — (f) : les numéros de ligne d'un texte qui nomment un chemin
/// de manuel (`user-manual`, `admin-manual`, `docs/manual`, `manual/fr`, `.tex`), lignes
/// de commentaire (`//`, `///`, `#` en premier caractère non blanc) ignorées.
fn g29_lignes_qui_nomment_un_manuel(texte: &str) -> Vec<usize> {
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            let t = l.trim_start();
            !t.starts_with("//") && !t.starts_with('#') && G29_JETONS.is_match(l)
        })
        .map(|(i, _)| i + 1)
        .collect()
}

/// **Fonction pure de G29** — (f) : les fichiers balayés qui nomment un chemin de manuel
/// sans être dans la liste fermée, et les entrées de la liste qui ne nomment plus rien
/// (ou n'existent plus). Un fichier qui n'est pas de l'UTF-8 est ignoré.
fn g29_controler_lecteurs(fichiers: &[(String, Vec<u8>)], autorises: &[&str]) -> Vec<String> {
    let mut erreurs = Vec::new();
    let mut vus: BTreeSet<&str> = BTreeSet::new();
    for (chemin, octets) in fichiers {
        if !g29_dans_le_balayage(chemin) {
            continue;
        }
        let Ok(texte) = std::str::from_utf8(octets) else {
            continue;
        };
        let lignes = g29_lignes_qui_nomment_un_manuel(texte);
        if lignes.is_empty() {
            continue;
        }
        if autorises.contains(&chemin.as_str()) {
            vus.insert(chemin.as_str());
        } else {
            erreurs.push(format!(
                "(f) {chemin}, ligne(s) {lignes:?} : nomme un chemin de manuel hors de la liste fermée — lire par `lire()` ou `texte_manuel_assemble`, ou s'ajouter à G29_LECTEURS_AUTORISES avec une phrase de justification"
            ));
        }
    }
    for a in autorises {
        if !vus.contains(a) {
            erreurs.push(format!(
                "(f) {a} : dans la liste fermée des lecteurs, mais absent ou ne nommant plus aucun chemin de manuel — le retirer de G29_LECTEURS_AUTORISES"
            ));
        }
    }
    erreurs
}

/// Fichiers versionnés **et** non suivis non ignorés (`git ls-files -co --exclude-standard`),
/// pour qu'un fichier neuf soit vu avant son commit ; un fichier supprimé est sauté.
fn g29_fichiers_du_depot() -> Vec<(String, Vec<u8>)> {
    let sortie = std::process::Command::new("git")
        .args(["ls-files", "-z", "-co", "--exclude-standard"])
        .current_dir(racine())
        .output()
        .expect("git ls-files doit tourner pour G29 (f)");
    assert!(sortie.status.success(), "git ls-files a échoué");
    String::from_utf8(sortie.stdout)
        .expect("chemins UTF-8")
        .split('\0')
        .filter(|c| !c.is_empty())
        .filter_map(|c| {
            std::fs::read(racine().join(c))
                .ok()
                .map(|o| (c.to_string(), o))
        })
        .collect()
}

/// Les noms (sans `.tex`) des fichiers `.tex` de `chapitres/<manuel>/` ; panique si le
/// dossier manque.
fn g29_fichiers_de_chapitre(manuel: &str) -> BTreeSet<String> {
    let dossier = racine().join(manuel::dossier_chapitres(manuel));
    std::fs::read_dir(&dossier)
        .unwrap_or_else(|e| panic!("G29 — lecture de {}: {e}", dossier.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("tex"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect()
}

/// **G29** (#1507, story 77-0) — les manuels coupés en chapitres sont cohérents : maîtres,
/// chapitres, liste fermée et lecteurs. Positifs de lecture dérivés de la liste : autant de
/// fichiers de chapitre lus, et de `\section`, que la liste compte de lignes pour le
/// manuel ; jamais zéro.
#[test]
fn g29_les_manuels_coupes_sont_coherents() {
    let liste = std::fs::read_to_string(racine().join(manuel::LISTE_CHAPITRES))
        .expect("G29 — docs/manual/chapitres.txt");
    let mut fichiers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (m, _) in manuel::MANUELS_COUPES {
        fichiers.insert(m.to_string(), g29_fichiers_de_chapitre(m));
    }
    let mut erreurs = g29_controler_liste(&liste, &fichiers);
    for (m, maitre) in manuel::MANUELS_COUPES {
        let noms = manuel::chapitres_de(m);
        assert!(!noms.is_empty(), "G29 — {m} : aucun chapitre dans la liste");
        let brut = std::fs::read_to_string(racine().join(maitre))
            .unwrap_or_else(|e| panic!("G29 — {maitre}: {e}"));
        erreurs.extend(g29_controler_maitre(m, &brut, &fichiers[m], &noms));
        let mut lus = 0;
        let mut sections = 0;
        for nom in &fichiers[m] {
            let rel = format!("{}/{nom}.tex", manuel::dossier_chapitres(m));
            let texte = std::fs::read_to_string(racine().join(&rel))
                .unwrap_or_else(|e| panic!("G29 — {rel}: {e}"));
            erreurs.extend(g29_controler_chapitre(&rel, &texte));
            lus += usize::from(!texte.trim().is_empty());
            sections += manuel::compter_sections(&texte);
        }
        // Positifs de lecture : dérivés de la liste, jamais un nombre écrit ici. Agrégés aux
        // erreurs (et non `assert`) pour que le message de la clause fautive s'affiche aussi.
        if lus != noms.len() || sections != noms.len() || lus == 0 {
            erreurs.push(format!(
                "positif de lecture — {m} : {lus} chapitres lus non vides et {sections} \\section lus, {} attendus (liste)",
                noms.len()
            ));
        }
    }
    let autorises: Vec<&str> = G29_LECTEURS_AUTORISES.iter().map(|(c, _)| *c).collect();
    let depot = g29_fichiers_du_depot();
    assert!(
        depot.len() > 1000,
        "G29 (f) — fichiers lus : {}",
        depot.len()
    );
    erreurs.extend(g29_controler_lecteurs(&depot, &autorises));
    assert!(erreurs.is_empty(), "G29 :\n{}", erreurs.join("\n"));
}

/// G29 (e) — témoins des fonctions pures, sur textes fabriqués.
#[test]
fn g29_temoins_sur_textes_fabriques() {
    let noms = |v: &[&str]| -> Vec<String> { v.iter().map(|s| s.to_string()).collect() };
    let ens = |v: &[&str]| -> BTreeSet<String> { v.iter().map(|s| s.to_string()).collect() };
    let liste = noms(&["un", "deux"]);
    let fich = ens(&["un", "deux"]);
    let bon = "\\begin{document}\n\\input{chapitres/utilisateur/un}\n% note\n\n\\input{chapitres/utilisateur/deux}\n\\clearpage\n\\end{document}\n";
    assert!(g29_controler_maitre("utilisateur", bon, &fich, &liste).is_empty());
    let rouge = |texte: &str, fich: &BTreeSet<String>, clause: &str| {
        let e = g29_controler_maitre("utilisateur", texte, fich, &liste);
        assert!(
            e.iter().any(|x| x.starts_with(clause)),
            "{clause} non vu : {e:?}\n{texte}"
        );
    };
    // (a) fichier absent ; `\input` d'un autre manuel ; aucun `\input`.
    rouge(bon, &ens(&["un"]), "(a)");
    rouge(
        &bon.replace("utilisateur/deux", "administration/deux"),
        &fich,
        "(a)",
    );
    rouge("\\begin{document}\ntexte\n\\end{document}\n", &fich, "(a)");
    // (a) regex ancrée : un `%\input` est un commentaire, donc le fichier n'est pas cité (b).
    rouge(
        &bon.replace(
            "\\input{chapitres/utilisateur/deux}",
            "%\\input{chapitres/utilisateur/deux}",
        ),
        &fich,
        "(b)",
    );
    // (b) un `\input` retiré ; un `\input` en double.
    rouge(
        &bon.replace("\\input{chapitres/utilisateur/deux}\n", ""),
        &fich,
        "(b)",
    );
    rouge(
        &bon.replace(
            "\\input{chapitres/utilisateur/deux}\n",
            "\\input{chapitres/utilisateur/deux}\n\\input{chapitres/utilisateur/deux}\n",
        ),
        &fich,
        "(b)",
    );
    // (d) `\section` et `\subsection` au maître, en colonne 0 ou indentés ; commentaire ignoré.
    for s in [
        "\\section{X}",
        "  \\section{X}",
        "\\subsection{Y}",
        "\t\\subsection{Y}",
    ] {
        rouge(
            &bon.replace(
                "\\begin{document}\n",
                &format!("\\begin{{document}}\n{s}\n"),
            ),
            &fich,
            "(d)",
        );
    }
    assert!(
        g29_controler_maitre(
            "utilisateur",
            &bon.replace("\\begin{document}\n", "\\begin{document}\n% \\section{X}\n"),
            &fich,
            &liste
        )
        .is_empty()
    );
    // (d bis) du texte entre deux `\input`.
    rouge(
        &bon.replace("% note", "Une phrase égarée."),
        &fich,
        "(d bis)",
    );
    // (d bis) du texte après le dernier `\input`, avant le `\clearpage` de fin ; et une fin
    // sans `\clearpage`.
    rouge(
        &bon.replace(
            "deux}\n\\clearpage",
            "deux}\nUne phrase égarée.\n\\clearpage",
        ),
        &fich,
        "(d bis)",
    );
    rouge(&bon.replace("\\clearpage\n", ""), &fich, "(d bis)");
    // (d bis) un maître en fins de ligne CRLF.
    rouge(&bon.replace('\n', "\r\n"), &fich, "(d bis)");
    // (h) marqueur de conflit au maître.
    rouge(&bon.replace("% note", "<<<<<<< HEAD"), &fich, "(h)");
    // (i) ordre différent de la liste.
    let inverse = "\\input{chapitres/utilisateur/deux}\n\\input{chapitres/utilisateur/un}\n";
    rouge(inverse, &fich, "(i)");

    // (c) un seul `\section` par chapitre, indenté compris ; (h) dans un chapitre.
    assert!(g29_controler_chapitre("c", "%%──\n\\section{Un}\\label{sec:un}\ntexte\n").is_empty());
    let c = |t: &str, clause: &str| {
        let e = g29_controler_chapitre("c", t);
        assert!(e.iter().any(|x| x.starts_with(clause)), "{clause} : {e:?}");
    };
    c("\\section{Un}\ntexte\n\\section{Deux}\n", "(c)");
    c("\\section{Un}\n  \\section{Deux}\n", "(c)");
    c("texte sans section\n", "(c)");
    c("", "(c)");
    c("\\section{Un}\n=======\n", "(h)");
    assert!(
        g29_controler_chapitre("c", "\\section{Un}\\label{sec:un}\n% \\section{Deux}\n").is_empty()
    );
    // (d ter) le `\section` d'un chapitre porte un `\label` sur sa ligne ou sur la suivante.
    assert!(g29_controler_chapitre("c", "\\section{Un}\\label{sec:un}\ntexte\n").is_empty());
    assert!(g29_controler_chapitre("c", "\\section{Un}\n\\label{sec:un}\ntexte\n").is_empty());
    c("\\section{Un}\ntexte\n", "(d ter)");
    c("\\section{Un}\ntexte\n\\label{sec:loin}\n", "(d ter)");
    c("\\section{Un}\n% \\label{sec:un}\n", "(d ter)");
    c("\\section{Un} % \\label{sec:un}\n", "(d ter)");
    c("\\section{Un}\n\\label{fig:un}\n", "(d ter)");

    // (g) liste et fichiers.
    let fichiers: BTreeMap<String, BTreeSet<String>> = [
        ("utilisateur".to_string(), ens(&["un", "deux"])),
        ("administration".to_string(), ens(&["trois"])),
    ]
    .into_iter()
    .collect();
    let bonne = "# c\nutilisateur/un\nutilisateur/deux\n\nadministration/trois\n";
    assert!(g29_controler_liste(bonne, &fichiers).is_empty());
    let g = |t: &str, attendu: &str| {
        let e = g29_controler_liste(t, &fichiers);
        assert!(
            e.iter().any(|x| x.contains(attendu)),
            "« {attendu} » : {e:?}"
        );
    };
    g(
        "utilisateur/un\nadministration/trois\n",
        "ajouter la ligne `utilisateur/deux`",
    );
    g(
        &format!("{bonne}utilisateur/quatre\n"),
        "retirer la ligne, ou créer le fichier",
    );
    g(&format!("{bonne}utilisateur/un\n"), "ligne en double");
    g(&bonne.replace('\n', "\r\n"), "retour chariot");
    g(&format!("{bonne}autre/x\n"), "n'est pas de la forme");

    // (f) lecteurs.
    let f = |c: &str, t: &str| (c.to_string(), t.as_bytes().to_vec());
    let depot = vec![
        f("scripts/lit.sh", "cat docs/manual/fr/user-manual.tex\n"),
        f(
            "crates/x/src/lib.rs",
            "/// voir admin-manual.tex\nfn f() {}\n",
        ),
        f("scripts/y.py", "# un commentaire docs/manual\nprint(1)\n"),
        f("docs/guide.md", "docs/manual/fr/user-manual.tex\n"),
        f(
            "docs/manual/fr/chapitres/utilisateur/a.tex",
            "\\input{x.tex}\n",
        ),
        f("_bmad-output/fiche.md", "user-manual.tex\n"),
        f("crates/kesh-api/tests/textes_coherents.rs", "user-manual\n"),
        f("frontend/glob.ts", "const g = '**/*.tex';\n"),
        f("frontend/manual.ts", "const m = 'manual/fr';\n"),
        (
            "image.png".to_string(),
            vec![0xff, 0xfe, b'.', b't', b'e', b'x'],
        ),
    ];
    let e = g29_controler_lecteurs(&depot, &["scripts/lit.sh"]);
    assert_eq!(e.len(), 2, "{e:#?}");
    assert!(e.iter().any(|x| x.starts_with("(f) frontend/glob.ts")));
    assert!(e.iter().any(|x| x.starts_with("(f) frontend/manual.ts")));
    assert!(
        e[0].contains("lire()"),
        "le message dit quoi faire : {}",
        e[0]
    );
    let e = g29_controler_lecteurs(
        &depot,
        &[
            "scripts/lit.sh",
            "frontend/glob.ts",
            "frontend/manual.ts",
            "scripts/disparu.sh",
        ],
    );
    assert_eq!(e.len(), 1, "{e:#?}");
    assert!(e[0].contains("scripts/disparu.sh") && e[0].contains("le retirer"));
}

// ---------------------------------------------------------------------------
// G28 — les libellés des réglages TVA égalent les listes closes du serveur (Story tva1-3)
// ---------------------------------------------------------------------------

/// Les deux tables de l'écran *Paramètres → TVA* (Story tva1-3, AC-16, C-3-27).
const TABLE_DES_REGLAGES_TVA: &str =
    "frontend/src/lib/features/vat-settings/vat-settings-labels.ts";
const OUVERTURE_DES_AVERTISSEMENTS: &str = "export const VAT_SETTINGS_WARNING_LABELS";
const OUVERTURE_DES_REFUS: &str = "export const VAT_SETTINGS_REFUSAL_LABELS";

/// Le suffixe de clé d'un code : `NET_TAX_RATE_TOO_EARLY` → `net-tax-rate-too-early`,
/// `VAT_YEAR_FILED` → `year-filed` (le préfixe `VAT_` et le `SETTINGS_` de
/// `VAT_SETTINGS_REASON_REQUIRED` sont retirés).
fn suffixe_de_code(code: &str) -> String {
    let c = code.strip_prefix("VAT_").unwrap_or(code);
    let c = c.strip_prefix("SETTINGS_").unwrap_or(c);
    c.to_lowercase().replace('_', "-")
}

/// Les variables `{ $x }` d'une valeur de catalogue, triées.
fn variables_fluent(valeur: &str) -> Vec<String> {
    let v = Regex::new(r"\{\s*\$(\w+)\s*\}").unwrap();
    let mut out: Vec<String> = v.captures_iter(valeur).map(|c| c[1].to_string()).collect();
    out.sort();
    out.dedup();
    out
}

#[test]
fn g28_l_extracteur_parametre_lit_une_autre_ouverture() {
    let source = "export const VAT_SETTINGS_WARNING_LABELS: R = {\n\tMID_YEAR_CHANGE: ['mid-year-change', 'a'],\n};\nexport const MANUAL_STATEMENT_REASON_LABELS: R = {\n\trequired: ['required', 'b'],\n};\n";
    assert_eq!(
        cles_d_une_table(source, OUVERTURE_DES_AVERTISSEMENTS),
        Ok(vec!["MID_YEAR_CHANGE".to_string()])
    );
    assert_eq!(
        cles_de_la_table_des_reason(source),
        Ok(vec!["required".to_string()])
    );
    assert!(cles_d_une_table(source, OUVERTURE_DES_REFUS).is_err());
    assert_eq!(suffixe_de_code("VAT_YEAR_FILED"), "year-filed");
    assert_eq!(
        suffixe_de_code("VAT_SETTINGS_REASON_REQUIRED"),
        "reason-required"
    );
    assert_eq!(suffixe_de_code("MID_YEAR_CHANGE"), "mid-year-change");
    assert_eq!(
        variables_fluent("Année { $year } : { $years }."),
        ["year", "years"]
    );
}

/// **G28** (Story tva1-3, AC-16, C-3-27, C-3-30) — les tables des libellés de l'écran des
/// réglages TVA ont exactement les codes des listes closes de `kesh-core`, dans les deux
/// sens (`CodeAvertissement::ALL`, `CODES_REFUS`) ; chaque code a sa clé dans les **quatre**
/// catalogues, et l'entrée d'un avertissement porte **exactement** les variables que
/// déclare `CodeAvertissement::parametres` (un libellé paramétré n'est vu ni par
/// `i18n-entrees-a-variables.test.ts`, qui ne lit que les sites à clé littérale, ni par
/// une autre garde).
#[test]
fn g28_les_libelles_des_reglages_tva_egalent_les_listes_closes() {
    use kesh_core::accounting::vat_settings::{CODES_REFUS, CodeAvertissement};
    use std::collections::BTreeSet;

    let source = lire(TABLE_DES_REGLAGES_TVA);
    let mut ecarts = Vec::new();
    for (ouverture, serveur, famille) in [
        (
            OUVERTURE_DES_AVERTISSEMENTS,
            CodeAvertissement::ALL
                .iter()
                .map(|c| c.as_str())
                .collect::<BTreeSet<_>>(),
            "vat-settings-warning-",
        ),
        (
            OUVERTURE_DES_REFUS,
            CODES_REFUS.iter().copied().collect::<BTreeSet<_>>(),
            "vat-settings-refusal-",
        ),
    ] {
        let cles = cles_d_une_table(&source, ouverture)
            .unwrap_or_else(|e| panic!("{TABLE_DES_REGLAGES_TVA} : {e}"));
        let table: BTreeSet<&str> = cles.iter().map(String::as_str).collect();
        assert_eq!(table.len(), cles.len(), "clé en double : {cles:?}");
        for c in serveur.difference(&table) {
            ecarts.push(format!("{famille} : code sans libellé {c}"));
        }
        for c in table.difference(&serveur) {
            ecarts.push(format!("{famille} : libellé sans code {c}"));
        }
        for code in &serveur {
            let cle = format!("{famille}{}", suffixe_de_code(code));
            let attendues: Vec<String> = CodeAvertissement::ALL
                .iter()
                .find(|c| c.as_str() == *code)
                .map(|c| {
                    let mut v: Vec<String> = c.parametres().iter().map(|p| p.to_string()).collect();
                    v.sort();
                    v
                })
                .unwrap_or_default();
            for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
                match catalogue(locale).get(&cle) {
                    None => ecarts.push(format!("{locale} : clé {cle} absente")),
                    Some(valeur) if variables_fluent(valeur) != attendues => ecarts.push(format!(
                        "{locale} : {cle} porte {:?}, attendu {attendues:?}",
                        variables_fluent(valeur)
                    )),
                    Some(_) => {}
                }
            }
        }
    }
    assert!(
        ecarts.is_empty(),
        "G28 — écarts :\n  - {}",
        ecarts.join("\n  - ")
    );
}

// ---------------------------------------------------------------------------
// G31 — les règles de l'écran des codes TVA sont le miroir de celles du serveur
// G32 — les tables de libellés de l'écran des codes TVA égalent les ensembles fermés
// (Story tva1-1b, #394, AC-1, AC-2 ; G28 et G29 sur sa branche, renumérotées à la reprise de
// l'Epic 81 du 2026-12-05 : G28 est aux réglages TVA de la tva1-3, G29 aux manuels coupés,
// G30 à la vitrine du README de la v0.24.1)
// ---------------------------------------------------------------------------

/// Les règles proposées par l'écran (miroir du tableau de l'AC-4 de tva1-1a).
const TABLE_DES_REGLES_CODES: &str = "frontend/src/lib/features/vat-codes/vat-codes.rules.ts";
const OUVERTURE_DES_REGLES: &str = "export const VAT_CODE_RULES";
const OUVERTURE_PART_DEDUCTIBLE: &str = "export const GENRES_A_PART_DEDUCTIBLE";
/// Story 85-6b2 (AC-3) — les deux listes de l'attribut d'autoliquidation.
const OUVERTURE_GENRES_AUTOLIQUIDATION: &str = "export const GENRES_A_AUTOLIQUIDATION";
const OUVERTURE_CHIFFRES_AUTOLIQUIDATION: &str = "export const CHIFFRES_A_AUTOLIQUIDATION";

/// Les tables de libellés de l'écran.
const TABLE_DES_LIBELLES_CODES: &str = "frontend/src/lib/features/vat-codes/vat-codes-labels.ts";

/// La table des libellés des méthodes, partagée par les écrans des réglages et des codes
/// (Story 81-6, AC-5).
const TABLE_DES_LIBELLES_METHODES: &str = "frontend/src/lib/shared/utils/vat-method-label.ts";

/// Une règle : genre, chiffre (`None` : vente imposable), `required` ou `forbidden`.
type RegleCode = (String, Option<u16>, String);

/// **Fonction pure de G31** — les règles de `VAT_CODE_RULES`, une entrée par ligne de la forme
/// `{ kind: '<genre>', formBox: <chiffre|null>, category: '<required|forbidden>' },`, lues par
/// l'extracteur unique (fermeture `];`).
fn regles_de_l_ecran(source: &str) -> Result<Vec<RegleCode>, String> {
    let entree = Regex::new(
        r"^\{ kind: '([a-z_]+)', formBox: (null|\d+), category: '(required|forbidden)' \},$",
    )
    .expect("motif valide");
    entrees_d_une_table(source, OUVERTURE_DES_REGLES, &entree, "];")?
        .into_iter()
        .map(|g| {
            let chiffre = match g[1].as_str() {
                "null" => None,
                n => Some(n.parse::<u16>().map_err(|e| format!("chiffre {n} : {e}"))?),
            };
            Ok((g[0].clone(), chiffre, g[2].clone()))
        })
        .collect()
}

/// Les règles du **serveur**, déduites de `valider_code` seul (et non recopiées) : pour chaque
/// genre et chaque chiffre de `None` et de 0 à 999, un couple admis avec une catégorie et
/// refusé sans est `required`, l'inverse `forbidden`, refusé des deux façons non admis.
fn regles_du_serveur() -> std::collections::BTreeSet<RegleCode> {
    use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatCodeRules, valider_code};
    let mut out = std::collections::BTreeSet::new();
    for kind in VatCodeKind::ALL {
        for form_box in std::iter::once(None).chain((0u16..=999).map(Some)) {
            let regles = |cat: Option<&'static str>| VatCodeRules {
                kind,
                form_box,
                rate_category: cat,
                methods: MethodSet::EFFECTIVE,
                deductible_pct: rust_decimal::Decimal::new(100, 0),
                reverse_charge: false,
                activity: false,
            };
            let avec = valider_code(&regles(Some("normal"))).is_ok();
            let sans = valider_code(&regles(None)).is_ok();
            let categorie = match (avec, sans) {
                (true, false) => "required",
                (false, true) => "forbidden",
                (false, false) => continue,
                (true, true) => panic!("{kind} {form_box:?} : catégorie ni exigée ni interdite"),
            };
            out.insert((kind.as_str().to_string(), form_box, categorie.to_string()));
        }
    }
    out
}

#[test]
fn g31_l_extracteur_des_regles_et_des_listes() {
    // Témoin vert : une entrée par ligne, chiffre ou `null`.
    let ok = "export const VAT_CODE_RULES: readonly R[] = [\n\t{ kind: 'sale', formBox: null, category: 'required' },\n\t{ kind: 'sale', formBox: 200, category: 'forbidden' },\n];\n";
    assert_eq!(
        regles_de_l_ecran(ok),
        Ok(vec![
            ("sale".to_string(), None, "required".to_string()),
            ("sale".to_string(), Some(200), "forbidden".to_string()),
        ])
    );
    // Témoins rouges : bloc absent, non fermé, vide, commentaire dans le bloc, entrée sur
    // deux lignes, catégorie inconnue.
    assert!(regles_de_l_ecran("const AUTRE = [];").is_err());
    assert!(regles_de_l_ecran(
        "export const VAT_CODE_RULES = [\n\t{ kind: 'sale', formBox: null, category: 'required' },"
    )
    .is_err());
    assert!(regles_de_l_ecran("export const VAT_CODE_RULES = [\n];").is_err());
    assert!(regles_de_l_ecran(
        "export const VAT_CODE_RULES = [\n\t// note\n\t{ kind: 'sale', formBox: null, category: 'required' },\n];"
    )
    .is_err());
    assert!(regles_de_l_ecran(
        "export const VAT_CODE_RULES = [\n\t{ kind: 'sale',\n\t formBox: null, category: 'required' },\n];"
    )
    .is_err());
    assert!(regles_de_l_ecran(
        "export const VAT_CODE_RULES = [\n\t{ kind: 'sale', formBox: null, category: 'maybe' },\n];"
    )
    .is_err());
    // Une mention en commentaire avant la déclaration n'est pas la table.
    let mention = "/** `export const VAT_CODE_RULES = [` */\nexport const VAT_CODE_RULES: R = [\n\t{ kind: 'outside', formBox: 900, category: 'forbidden' },\n];\n";
    assert_eq!(regles_de_l_ecran(mention).map(|r| r.len()), Ok(1));

    // La liste sur une ligne. (Story 81-6, AC-2 : la liste `CHIFFRES_NON_PROPOSES`, qui
    // n'avait que 200, a disparu ; les témoins rouges s'éprouvent sur la liste qui reste.)
    assert_eq!(
        liste_sur_une_ligne(
            "export const GENRES_A_PART_DEDUCTIBLE: readonly K[] = ['purchase', 'acquisition'];",
            OUVERTURE_PART_DEDUCTIBLE
        ),
        Ok(vec!["purchase".to_string(), "acquisition".to_string()])
    );
    // Témoins rouges : absente, sur plusieurs lignes, vide, élément d'une autre forme.
    assert!(liste_sur_une_ligne("const X = [1];", OUVERTURE_PART_DEDUCTIBLE).is_err());
    assert!(
        liste_sur_une_ligne(
            "export const GENRES_A_PART_DEDUCTIBLE = [\n\t'purchase',\n];",
            OUVERTURE_PART_DEDUCTIBLE
        )
        .is_err()
    );
    assert!(
        liste_sur_une_ligne(
            "export const GENRES_A_PART_DEDUCTIBLE = [];",
            OUVERTURE_PART_DEDUCTIBLE
        )
        .is_err()
    );
    assert!(
        liste_sur_une_ligne(
            "export const GENRES_A_PART_DEDUCTIBLE = [2 + 0];",
            OUVERTURE_PART_DEDUCTIBLE
        )
        .is_err()
    );
}

/// **G31** (Story tva1-1b, #394, AC-1, C-1b-3, C-1b-5) — la table des règles de l'écran
/// (`VAT_CODE_RULES`) est le **miroir exact** de celles du serveur, dans les deux sens, le
/// couple « vente, aucun chiffre » compris : déduites de `valider_code` (chiffres de 0 à 999)
/// et égales aux couples de `VatCodeKind::form_boxes()` (sans 200, total que le décompte
/// calcule, Story 81-6), et `GENRES_A_PART_DEDUCTIBLE` égale les genres pour lesquels
/// `valider_code` admet une part déductible de 50 (champs par ailleurs valides).
#[test]
fn g31_les_regles_de_l_ecran_des_codes_tva_sont_celles_du_serveur() {
    use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatCodeRules, valider_code};
    use std::collections::BTreeSet;

    let source = lire(TABLE_DES_REGLES_CODES);
    let lues = regles_de_l_ecran(&source)
        .unwrap_or_else(|e| panic!("G31 — {TABLE_DES_REGLES_CODES} : {e}"));
    let ecran: BTreeSet<RegleCode> = lues.iter().cloned().collect();
    assert_eq!(ecran.len(), lues.len(), "G31 — règle en double : {lues:?}");
    let serveur = regles_du_serveur();
    let manquantes: Vec<_> = serveur.difference(&ecran).collect();
    let en_trop: Vec<_> = ecran.difference(&serveur).collect();
    assert!(
        manquantes.is_empty() && en_trop.is_empty(),
        "G31 — règles du serveur absentes de l'écran : {manquantes:?} ; règles de l'écran inconnues du serveur : {en_trop:?}"
    );

    // Les couples admis égalent `form_boxes()`, plus « genre, aucun chiffre » pour les
    // genres de `chiffre_facultatif` (Story 81-1c, AC-10 ; l'acquisition portant le chiffre
    // de sa déduction depuis la Story 83-4a ; la vente, et l'achat sans impôt préalable
    // depuis la Story 85-7a).
    let couples: BTreeSet<(String, Option<u16>)> =
        serveur.iter().map(|(k, b, _)| (k.clone(), *b)).collect();
    let mut attendus: BTreeSet<(String, Option<u16>)> = VatCodeKind::ALL
        .iter()
        .flat_map(|k| {
            k.form_boxes()
                .iter()
                .map(move |b| (k.as_str().to_string(), Some(*b)))
        })
        .collect();
    for k in VatCodeKind::ALL
        .iter()
        .filter(|k| kesh_core::accounting::vat_codes::chiffre_facultatif(**k))
    {
        attendus.insert((k.as_str().to_string(), None));
    }
    assert_eq!(
        couples, attendus,
        "G31 — valider_code et form_boxes() divergent"
    );

    // Les genres à part déductible : ceux dont **une** règle au moins l'admet (Story
    // 85-7a, revue de code P3 : l'achat sans impôt préalable n'en porte pas, l'achat
    // à 400 ou 405 si).
    let ecran_part: BTreeSet<String> = liste_sur_une_ligne(&source, OUVERTURE_PART_DEDUCTIBLE)
        .unwrap_or_else(|e| panic!("G31 — {TABLE_DES_REGLES_CODES} : {e}"))
        .into_iter()
        .collect();
    let serveur_part: BTreeSet<String> = VatCodeKind::ALL
        .iter()
        .filter(|k| {
            serveur
                .iter()
                .filter(|(g, _, _)| g == k.as_str())
                .any(|(_, form_box, cat)| {
                    valider_code(&VatCodeRules {
                        kind: **k,
                        form_box: *form_box,
                        rate_category: (cat == "required").then_some("normal"),
                        methods: MethodSet::EFFECTIVE,
                        deductible_pct: rust_decimal::Decimal::new(50, 0),
                        reverse_charge: false,
                        activity: false,
                    })
                    .is_ok()
                })
        })
        .map(|k| k.as_str().to_string())
        .collect();
    assert_eq!(
        ecran_part, serveur_part,
        "G31 — genres à part déductible de l'écran ≠ ceux de valider_code"
    );

    // Revue de code P4 (LOW-1) — la part déductible **par chiffre** : l'écran la
    // propose (`hasDeductible(kind, formBox)`) pour un genre de la liste dont la règle
    // n'interdit pas la catégorie ; le serveur l'admet si `valider_code` accepte 50
    // sur cette règle. Les deux ensembles de (genre, chiffre) sont égaux — l'achat
    // sans impôt préalable, s'il admettait 50, ferait rougir.
    let ecran_par_chiffre: BTreeSet<(String, Option<u16>)> = serveur
        .iter()
        .filter(|(k, _, cat)| ecran_part.contains(k) && cat != "forbidden")
        .map(|(k, b, _)| (k.clone(), *b))
        .collect();
    let serveur_par_chiffre: BTreeSet<(String, Option<u16>)> = serveur
        .iter()
        .filter(|(k, form_box, cat)| {
            let kind = VatCodeKind::ALL
                .into_iter()
                .find(|x| x.as_str() == k)
                .expect("genre connu");
            valider_code(&VatCodeRules {
                kind,
                form_box: *form_box,
                rate_category: (cat == "required").then_some("normal"),
                methods: MethodSet::EFFECTIVE,
                deductible_pct: rust_decimal::Decimal::new(50, 0),
                reverse_charge: false,
                activity: false,
            })
            .is_ok()
        })
        .map(|(k, b, _)| (k.clone(), *b))
        .collect();
    assert_eq!(
        ecran_par_chiffre, serveur_par_chiffre,
        "G31 — part déductible par (genre, chiffre) : écran ≠ valider_code"
    );

    // Revue de code P4 (LOW-4) — le chiffre oublié : sans chiffre, avec une catégorie,
    // l'écran dit « chiffre requis » (`validateVatCodeForm` : couple non admis, ou
    // `chiffreOublie` — règle « aucun chiffre » à catégorie interdite et un autre
    // chiffre du genre à catégorie exigée) exactement quand `valider_code` rend
    // `FormBoxRequired`.
    let ecran_chiffre_requis: BTreeSet<String> = VatCodeKind::ALL
        .iter()
        .filter(|k| {
            let du_genre: Vec<_> = ecran.iter().filter(|(g, _, _)| g == k.as_str()).collect();
            match du_genre.iter().find(|(_, b, _)| b.is_none()) {
                None => true,
                Some((_, _, cat)) => {
                    cat == "forbidden"
                        && du_genre
                            .iter()
                            .any(|(_, b, c)| b.is_some() && c == "required")
                }
            }
        })
        .map(|k| k.as_str().to_string())
        .collect();
    let serveur_chiffre_requis: BTreeSet<String> = VatCodeKind::ALL
        .iter()
        .filter(|k| {
            valider_code(&VatCodeRules {
                kind: **k,
                form_box: None,
                rate_category: Some("normal"),
                methods: MethodSet::EFFECTIVE,
                deductible_pct: rust_decimal::Decimal::new(100, 0),
                reverse_charge: false,
                activity: false,
            }) == Err(kesh_core::accounting::vat_codes::VatCodeRuleError::FormBoxRequired(**k))
        })
        .map(|k| k.as_str().to_string())
        .collect();
    assert_eq!(
        ecran_chiffre_requis, serveur_chiffre_requis,
        "G31 — « chiffre requis » sans chiffre avec catégorie : écran ≠ valider_code"
    );
}

/// Story 85-6b2 (AC-3) — témoins de l'extracteur sur les deux listes de l'attribut
/// d'autoliquidation : vert sur la forme attendue, rouge si la liste est absente, écrite sur
/// plusieurs lignes ou vide.
#[test]
fn g31_l_extracteur_des_listes_d_autoliquidation() {
    assert_eq!(
        liste_sur_une_ligne(
            "export const CHIFFRES_A_AUTOLIQUIDATION: readonly number[] = [220, 221];",
            OUVERTURE_CHIFFRES_AUTOLIQUIDATION
        ),
        Ok(vec!["220".to_string(), "221".to_string()])
    );
    assert_eq!(
        liste_sur_une_ligne(
            "export const GENRES_A_AUTOLIQUIDATION: readonly VatCodeKind[] = ['sale'];",
            OUVERTURE_GENRES_AUTOLIQUIDATION
        ),
        Ok(vec!["sale".to_string()])
    );
    assert!(liste_sur_une_ligne("const X = [220];", OUVERTURE_CHIFFRES_AUTOLIQUIDATION).is_err());
    assert!(
        liste_sur_une_ligne(
            "export const CHIFFRES_A_AUTOLIQUIDATION = [\n\t220,\n\t221,\n];",
            OUVERTURE_CHIFFRES_AUTOLIQUIDATION
        )
        .is_err()
    );
    assert!(
        liste_sur_une_ligne(
            "export const GENRES_A_AUTOLIQUIDATION = [];",
            OUVERTURE_GENRES_AUTOLIQUIDATION
        )
        .is_err()
    );
}

/// **G31, Story 85-6b2 (AC-3, C-6b2-5)** — l'attribut d'autoliquidation de l'écran des codes TVA
/// (`autoliquidationAdmise` : genre de `GENRES_A_AUTOLIQUIDATION`, chiffre de
/// `CHIFFRES_A_AUTOLIQUIDATION`, catégorie interdite par la table des règles de l'écran) admet
/// exactement les couples (genre, chiffre) que `valider_code` admet avec `reverse_charge: true` —
/// pour chaque genre, chaque chiffre de `None` et de 0 à 999, avec et sans catégorie ; et chaque
/// élément des deux listes sert (aucun genre ni chiffre de trop). Le corps de la fonction est
/// couvert par Vitest (`vat-codes.rules.test.ts`).
#[test]
fn g31_l_autoliquidation_de_l_ecran_des_codes_tva_est_celle_du_serveur() {
    use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatCodeRules, valider_code};
    use std::collections::BTreeSet;

    let source = lire(TABLE_DES_REGLES_CODES);
    let genres: BTreeSet<String> = liste_sur_une_ligne(&source, OUVERTURE_GENRES_AUTOLIQUIDATION)
        .unwrap_or_else(|e| panic!("G31 — {TABLE_DES_REGLES_CODES} : {e}"))
        .into_iter()
        .collect();
    let chiffres: BTreeSet<u16> = liste_sur_une_ligne(&source, OUVERTURE_CHIFFRES_AUTOLIQUIDATION)
        .unwrap_or_else(|e| panic!("G31 — {TABLE_DES_REGLES_CODES} : {e}"))
        .into_iter()
        .map(|c| {
            c.parse::<u16>()
                .unwrap_or_else(|e| panic!("G31 — chiffre d'autoliquidation {c} : {e}"))
        })
        .collect();
    let regles = regles_de_l_ecran(&source)
        .unwrap_or_else(|e| panic!("G31 — {TABLE_DES_REGLES_CODES} : {e}"));
    let ecran: BTreeSet<(String, Option<u16>)> = regles
        .iter()
        .filter(|(k, b, cat)| {
            genres.contains(k) && b.is_some_and(|b| chiffres.contains(&b)) && cat == "forbidden"
        })
        .map(|(k, b, _)| (k.clone(), *b))
        .collect();

    let mut serveur: BTreeSet<(String, Option<u16>)> = BTreeSet::new();
    for kind in VatCodeKind::ALL {
        for form_box in std::iter::once(None).chain((0u16..=999).map(Some)) {
            for categorie in [None, Some("normal")] {
                let admis = valider_code(&VatCodeRules {
                    kind,
                    form_box,
                    rate_category: categorie,
                    methods: MethodSet::EFFECTIVE,
                    deductible_pct: rust_decimal::Decimal::new(100, 0),
                    reverse_charge: true,
                    activity: false,
                })
                .is_ok();
                if admis {
                    assert!(
                        categorie.is_none(),
                        "G31 — attribut admis avec une catégorie : {kind} {form_box:?}"
                    );
                    serveur.insert((kind.as_str().to_string(), form_box));
                }
            }
        }
    }
    assert!(!serveur.is_empty(), "G31 — aucun code n'admet l'attribut");
    assert_eq!(
        ecran, serveur,
        "G31 — attribut d'autoliquidation : écran ≠ valider_code"
    );
    // Aucun élément des listes qui ne serve : un genre ou un chiffre de trop dirait une règle
    // que l'écran n'applique pas.
    let genres_servis: BTreeSet<String> = ecran.iter().map(|(k, _)| k.clone()).collect();
    let chiffres_servis: BTreeSet<u16> = ecran.iter().filter_map(|(_, b)| *b).collect();
    assert_eq!(
        genres, genres_servis,
        "G31 — GENRES_A_AUTOLIQUIDATION porte un genre sans effet"
    );
    assert_eq!(
        chiffres, chiffres_servis,
        "G31 — CHIFFRES_A_AUTOLIQUIDATION porte un chiffre sans effet"
    );
}

/// Le tableau de l'écran du fournisseur de paiement qui recopie `exige_l_assujettissement`.
const TABLE_HORS_ASSUJETTISSEMENT: &str = "frontend/src/lib/features/provider/vat-proposal.ts";
const OUVERTURE_HORS_ASSUJETTISSEMENT: &str = "export const HORS_ASSUJETTISSEMENT";

/// **Fonction pure de G31-bis** — les entrées de `HORS_ASSUJETTISSEMENT`, une par ligne de la
/// forme `{ kind: '<genre>', category: '<none|any>', formBox: '<none|any>' },` (fermeture `];`).
fn hors_assujettissement_de_l_ecran(source: &str) -> Result<Vec<(String, bool, bool)>, String> {
    let entree =
        Regex::new(r"^\{ kind: '([a-z_]+)', category: '(none|any)', formBox: '(none|any)' \},$")
            .expect("motif valide");
    Ok(
        entrees_d_une_table(source, OUVERTURE_HORS_ASSUJETTISSEMENT, &entree, "];")?
            .into_iter()
            .map(|g| (g[0].clone(), g[1] == "none", g[2] == "none"))
            .collect(),
    )
}

#[test]
fn g31_bis_l_extracteur_du_tableau_hors_assujettissement() {
    let ok = "export const HORS_ASSUJETTISSEMENT: readonly R[] = [\n\t{ kind: 'sale', category: 'none', formBox: 'any' },\n];\n";
    assert_eq!(
        hors_assujettissement_de_l_ecran(ok),
        Ok(vec![("sale".to_string(), true, false)])
    );
    assert!(hors_assujettissement_de_l_ecran("const X = [];").is_err());
    assert!(
        hors_assujettissement_de_l_ecran(
            "export const HORS_ASSUJETTISSEMENT = [\n\t{ kind: 'sale', category: 'maybe', formBox: 'any' },\n];"
        )
        .is_err()
    );
}

/// **G31-bis** (Story 85-7a, revue de code P3, MEDIUM-1) — le prédicat de l'écran du
/// fournisseur de paiement (`exigeLAssujettissement`, lu sur `HORS_ASSUJETTISSEMENT`) égale
/// `CodeLu::exige_l_assujettissement` du serveur, pour chaque genre, catégorie absente ou
/// posée, chiffre absent ou posé (code suisse ; l'écran écarte les autres juridictions).
#[test]
fn g31_bis_l_assujettissement_de_l_ecran_est_celui_du_serveur() {
    use kesh_core::accounting::juridiction::Juridiction;
    use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind};
    use kesh_core::accounting::vat_lines::CodeLu;

    let source = lire(TABLE_HORS_ASSUJETTISSEMENT);
    let table = hors_assujettissement_de_l_ecran(&source)
        .unwrap_or_else(|e| panic!("G31-bis — {TABLE_HORS_ASSUJETTISSEMENT} : {e}"));
    let mut ecarts = Vec::new();
    for kind in VatCodeKind::ALL {
        for categorie in [None, Some("normal")] {
            for form_box in [None, Some(400u16)] {
                let serveur = CodeLu {
                    kind,
                    jurisdiction: Juridiction::CH,
                    rate_category: categorie.map(str::to_string),
                    methods: MethodSet::ALL,
                    active: true,
                    deductible_pct: rust_decimal::Decimal::new(100, 0),
                    form_box,
                    reverse_charge: false,
                }
                .exige_l_assujettissement();
                let ecran = !table.iter().any(|(k, sans_categorie, sans_chiffre)| {
                    k == kind.as_str()
                        && (!sans_categorie || categorie.is_none())
                        && (!sans_chiffre || form_box.is_none())
                });
                if serveur != ecran {
                    ecarts.push((kind, categorie, form_box, serveur, ecran));
                }
            }
        }
    }
    assert!(
        ecarts.is_empty(),
        "G31-bis — (genre, catégorie, chiffre, serveur, écran) divergents : {ecarts:?}"
    );
}

/// **Fonction pure de G32** — les entrées `clé: ['suffixe', 'repli'],` d'une table de
/// libellés : `(clé, suffixe)`, lues par l'extracteur unique.
fn libelles_d_une_table(source: &str, ouverture: &str) -> Result<Vec<(String, String)>, String> {
    let entree = Regex::new(r"^'?([A-Za-z0-9_]+)'?\s*:\s*\['([a-z0-9-]+)',").expect("motif valide");
    Ok(entrees_d_une_table(source, ouverture, &entree, "};")?
        .into_iter()
        .map(|g| (g[0].clone(), g[1].clone()))
        .collect())
}

#[test]
fn g32_l_extracteur_des_tables_de_libelles() {
    let ok = "export const VAT_CODE_METHOD_LABELS: R = {\n\teffective: ['effective', 'A'],\n\tnet_tax_rate: ['net-tax-rate', 'B'],\n};\nexport const VAT_CODE_FORM_BOX_LABELS: R = {\n\t200: ['200', 'C'],\n};\n";
    assert_eq!(
        libelles_d_une_table(ok, "export const VAT_CODE_METHOD_LABELS"),
        Ok(vec![
            ("effective".to_string(), "effective".to_string()),
            ("net_tax_rate".to_string(), "net-tax-rate".to_string()),
        ])
    );
    assert_eq!(
        cles_d_une_table(ok, "export const VAT_CODE_FORM_BOX_LABELS"),
        Ok(vec!["200".to_string()])
    );
    // Témoins rouges : table absente, suffixe d'une autre forme, commentaire dans le bloc.
    assert!(libelles_d_une_table(ok, "export const VAT_CODE_KIND_LABELS").is_err());
    assert!(
        libelles_d_une_table(
            "export const T = {\n\tsale: [SUFFIXE, 'A'],\n};",
            "export const T"
        )
        .is_err()
    );
    assert!(
        libelles_d_une_table(
            "export const T = {\n\t// x\n\tsale: ['sale', 'A'],\n};",
            "export const T"
        )
        .is_err()
    );
}

/// **G32** (Story tva1-1b, #394, AC-2) — les trois tables de libellés de l'écran des codes
/// TVA (`vat-codes-labels.ts`) ont exactement les valeurs des ensembles fermés du serveur,
/// dans les deux sens : `VatCodeKind::ALL`, les chiffres de `form_boxes()` (sans 200, total
/// que le décompte calcule, Story 81-6) ; et, Story 81-6 (AC-6, C-6-6), la table des méthodes
/// de l'assistant partagé (`lib/shared/utils/vat-method-label.ts`, famille `vat-method-`),
/// `VatMethod::ALL` : **chaque table est lue dans son fichier**, par le même contrôle. Le
/// suffixe de clé est la valeur à tirets (`net_tax_rate` → `net-tax-rate`), et chaque clé
/// existe dans les quatre catalogues.
#[test]
fn g32_les_libelles_de_l_ecran_des_codes_tva_egalent_les_ensembles_fermes() {
    use kesh_core::accounting::vat_codes::{VatCodeKind, VatMethod};
    use std::collections::BTreeSet;

    let chiffres: BTreeSet<String> = VatCodeKind::ALL
        .iter()
        .flat_map(|k| k.form_boxes().iter().map(|b| b.to_string()))
        .collect();
    let tables: [(&str, &str, BTreeSet<String>, &str); 3] = [
        (
            TABLE_DES_LIBELLES_CODES,
            "export const VAT_CODE_KIND_LABELS",
            VatCodeKind::ALL
                .iter()
                .map(|k| k.as_str().to_string())
                .collect(),
            "vat-codes-kind-",
        ),
        (
            TABLE_DES_LIBELLES_METHODES,
            "export const VAT_METHOD_LABELS",
            VatMethod::ALL
                .iter()
                .map(|m| m.as_str().to_string())
                .collect(),
            "vat-method-",
        ),
        (
            TABLE_DES_LIBELLES_CODES,
            "export const VAT_CODE_FORM_BOX_LABELS",
            chiffres,
            "vat-codes-box-",
        ),
    ];
    let catalogues: Vec<(&str, HashMap<String, String>)> = ["fr-CH", "de-CH", "it-CH", "en-CH"]
        .into_iter()
        .map(|l| (l, catalogue(l)))
        .collect();
    let mut ecarts = Vec::new();
    for (fichier, ouverture, serveur, famille) in tables {
        let lues = libelles_d_une_table(&lire(fichier), ouverture)
            .unwrap_or_else(|e| panic!("G32 — {fichier} : {e}"));
        let table: BTreeSet<String> = lues.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(table.len(), lues.len(), "G32 — clé en double : {lues:?}");
        for v in serveur.difference(&table) {
            ecarts.push(format!("{famille} : valeur du serveur sans libellé {v}"));
        }
        for v in table.difference(&serveur) {
            ecarts.push(format!("{famille} : libellé sans valeur du serveur {v}"));
        }
        for (cle, suffixe) in &lues {
            if *suffixe != cle.replace('_', "-") {
                ecarts.push(format!("{famille} : suffixe « {suffixe} » pour {cle}"));
            }
            let cle_i18n = format!("{famille}{suffixe}");
            for (locale, cat) in &catalogues {
                if !cat.contains_key(&cle_i18n) {
                    ecarts.push(format!("{locale} : clé {cle_i18n} absente"));
                }
            }
        }
    }
    assert!(
        ecarts.is_empty(),
        "G32 — écarts :\n  - {}",
        ecarts.join("\n  - ")
    );
}

// ---------------------------------------------------------------------------
// G33 — les libellés du formulaire de décompte de la TVA, côté catalogue
// (Story 83-2a, AC-8 ; 83-2b l'étend à la table de l'écran, (e) et (f))
// ---------------------------------------------------------------------------

/// **G33** (a) à (d) — voir le tableau d'en-tête. Les listes viennent du code
/// (`CHIFFRES_DU_FORMULAIRE`, `CHIFFRES_COUVERTS` lu tel quel, les deux totaux de
/// `kesh-report`, `VatPeriodicity::ALL`, `CodeAvertissementFormulaire::ALL`),
/// jamais d'un nombre écrit ici ; assertion positive adossée (listes non vides,
/// catalogues lus).
#[test]
fn g33_les_libelles_du_formulaire_de_tva_dans_les_quatre_catalogues() {
    use kesh_api::services::formulaire_tva::cle_du_titre_d_avertissement;
    use kesh_core::accounting::vat_codes::{CHIFFRES_COUVERTS, VatMethod};
    use kesh_core::accounting::vat_form::{
        CHIFFRE_CORRECTION_PREALABLE, CHIFFRES_DU_FORMULAIRE, CodeAvertissementFormulaire,
    };
    use kesh_core::accounting::vat_settings::VatPeriodicity;
    use kesh_report::{CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE};
    use std::collections::BTreeSet;

    assert!(!CHIFFRES_DU_FORMULAIRE.is_empty() && !CHIFFRES_COUVERTS.is_empty());
    assert!(!CodeAvertissementFormulaire::ALL.is_empty());

    // (a) et (b) : les clés attendues, et les clés `vat-form-box-` qu'elles nomment.
    let mut sans_variable: Vec<String> = Vec::new();
    let mut boites_attendues: BTreeSet<String> = BTreeSet::new();
    for c in CHIFFRES_DU_FORMULAIRE {
        if CHIFFRES_COUVERTS.contains(&c) {
            sans_variable.push(format!("vat-codes-box-{c}"));
        } else {
            boites_attendues.insert(format!("vat-form-box-{c}"));
        }
    }
    for total in [CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE] {
        boites_attendues.insert(format!("vat-form-box-{total}"));
    }
    // (h) Story 86-5b : le 415 et le total 479 d'une méthode simple ont leur libellé
    // (`vat-form-box-<n>-simple`, bloc « Crédit d'impôt » du formulaire TDFN).
    for c in [CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_TOTAL_IMPOT_PREALABLE] {
        boites_attendues.insert(format!("vat-form-box-{c}-simple"));
    }
    sans_variable.extend(boites_attendues.iter().cloned());
    // (h) Story 86-5b : un titre du PDF par méthode, et les en-têtes de la section II
    // d'une méthode simple.
    let titres_du_pdf: BTreeSet<String> = VatMethod::ALL
        .iter()
        .map(|m| match m {
            VatMethod::Effective => "vat-form-pdf-title".to_string(),
            _ => format!("vat-form-pdf-title-{}", m.as_str().replace('_', "-")),
        })
        .collect();
    assert_eq!(titres_du_pdf.len(), VatMethod::ALL.len());
    sans_variable.extend(titres_du_pdf.iter().cloned());
    sans_variable.extend(
        [
            "vat-form-column-net-rate",
            "vat-form-column-flat-rate",
            "vat-form-column-turnover-gross",
        ]
        .map(String::from),
    );
    let periodes: Vec<String> = VatPeriodicity::ALL
        .iter()
        .map(|p| format!("vat-form-period-{}", p.as_str().replace('_', "-")))
        .collect();
    // (c) : les titres d'avertissement, sans variable.
    let titres: BTreeSet<String> = CodeAvertissementFormulaire::ALL
        .iter()
        .map(|c| cle_du_titre_d_avertissement(c.as_str()))
        .collect();
    assert_eq!(titres.len(), CodeAvertissementFormulaire::ALL.len());

    let mut ecarts = Vec::new();
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let cat = catalogue(locale);
        for cle in sans_variable.iter().chain(&titres) {
            match cat.get(cle) {
                None => ecarts.push(format!("{locale} : clé {cle} absente")),
                Some(v) if !variables_fluent(v).is_empty() => {
                    ecarts.push(format!("{locale} : {cle} porte une variable"))
                }
                Some(_) => {}
            }
        }
        for cle in &periodes {
            if !cat.contains_key(cle) {
                ecarts.push(format!("{locale} : clé {cle} absente"));
            }
        }
        // (d) : aucune clé orpheline, dans les deux familles.
        for cle in cat.keys() {
            if cle.starts_with("vat-form-box-") && !boites_attendues.contains(cle) {
                ecarts.push(format!("{locale} : clé orpheline {cle}"));
            }
            if cle.starts_with("vat-form-warning-") && !titres.contains(cle) {
                ecarts.push(format!("{locale} : clé orpheline {cle}"));
            }
            if cle.starts_with("vat-form-pdf-title") && !titres_du_pdf.contains(cle) {
                ecarts.push(format!("{locale} : clé orpheline {cle}"));
            }
        }
    }
    assert!(
        ecarts.is_empty(),
        "G33 — écarts :\n  - {}",
        ecarts.join("\n  - ")
    );
}

/// Les libellés et les nombres de structure de l'écran *Décompte TVA* (Story 83-2b, AC-12).
const TABLE_DU_FORMULAIRE_TVA: &str = "frontend/src/lib/features/vat-form/vat-form-labels.ts";

/// Une constante entière TypeScript **sur une ligne** (`export const NOM = 399;`, type facultatif),
/// de la même famille que [`liste_sur_une_ligne`] et qui échoue aussi fort (Story 83-2b, AC-12) :
/// la déclaration en début de ligne, la valeur entière seule avant `;`. Erreur si la déclaration est
/// introuvable (absente, ou écrite sur plusieurs lignes) ou si la valeur est illisible.
fn constante_entiere(source: &str, ouverture: &str) -> Result<i64, String> {
    let declaration = Regex::new(&format!(r"(?m)^{}[:= ][^\n]*$", regex::escape(ouverture)))
        .expect("motif valide");
    let ligne = declaration
        .find(source)
        .map(|m| m.as_str())
        .ok_or_else(|| format!("constante `{ouverture}` introuvable sur une ligne"))?;
    let valeur = Regex::new(r"=\s*(-?\d+);[ \t]*$").expect("motif valide");
    let c = valeur
        .captures(ligne)
        .ok_or_else(|| format!("valeur de `{ouverture}` illisible : {ligne}"))?;
    c[1].parse::<i64>()
        .map_err(|e| format!("valeur de `{ouverture}` illisible : {e}"))
}

/// Les entrées `CODE: ['suffixe', …]` d'une table de libellés : (clé, suffixe), par l'extracteur
/// unique ([`entrees_d_une_table`]).
fn cles_et_suffixes(source: &str, ouverture: &str) -> Result<Vec<(String, String)>, String> {
    let entree = Regex::new(r"^'?([A-Za-z0-9_]+)'?\s*:\s*\['([a-z0-9-]+)'").expect("motif valide");
    Ok(entrees_d_une_table(source, ouverture, &entree, "};")?
        .into_iter()
        .map(|mut g| {
            let suffixe = g.remove(1);
            (g.remove(0), suffixe)
        })
        .collect())
}

#[test]
fn g33_le_lecteur_de_constante_entiere() {
    let source = "/** `export const VAT_FORM_BOX_TAX_DUE = 1;` en commentaire */\nexport const VAT_FORM_BOX_TAX_DUE = 399;\nexport const VAT_FORM_BOX_TAX_DUE_V2 = 7;\nexport const AVEC_TYPE: number = 479;\nexport const MULTI =\n\t500;\nexport const TEXTE = 'a';\n";
    assert_eq!(
        constante_entiere(source, "export const VAT_FORM_BOX_TAX_DUE"),
        Ok(399)
    );
    assert_eq!(constante_entiere(source, "export const AVEC_TYPE"), Ok(479));
    // Témoins rouges : absente, sur plusieurs lignes, valeur illisible.
    assert!(constante_entiere(source, "export const ABSENTE").is_err());
    assert!(constante_entiere(source, "export const MULTI").is_err());
    assert!(constante_entiere(source, "export const TEXTE").is_err());
    let table = "export const T: R = {\n\tVAT_FORM_X: ['x', 'a'],\n\t'200': ['200', 'b'],\n};\n";
    assert_eq!(
        cles_et_suffixes(table, "export const T"),
        Ok(vec![
            ("VAT_FORM_X".to_string(), "x".to_string()),
            ("200".to_string(), "200".to_string())
        ])
    );
    assert!(cles_et_suffixes("export const T = {\n\tX: 'x',\n};\n", "export const T").is_err());
}

/// **G33** (e) et (f) — Story 83-2b, AC-12 : la table de l'écran.
///
/// (e) les clés de `VAT_FORM_BOX_LABELS` égalent (`CHIFFRES_DU_FORMULAIRE` privé de
/// `CHIFFRES_COUVERTS`, lu tel quel) ∪ {`CHIFFRE_TOTAL_IMPOT_DU`, `CHIFFRE_TOTAL_IMPOT_PREALABLE`},
/// dans les deux sens, chaque suffixe égal à sa clé ; les constantes de structure de l'écran égalent
/// les `CHIFFRE_*` de `kesh-core` et de `kesh-report` qu'elles reflètent.
///
/// (f) les clés de `VAT_FORM_WARNING_LABELS` égalent `CodeAvertissementFormulaire::ALL`, dans
/// les deux sens, chaque suffixe égal à celui de `cle_du_titre_d_avertissement` ; celles de
/// `VAT_FORM_UNAVAILABLE_LABELS` égalent `MotifFormulaireIndisponible::ALL`, chacune sa clé
/// `vat-form-unavailable-<motif en kebab>` dans les quatre catalogues. Assertion positive adossée :
/// tables non vides.
#[test]
fn g33_la_table_de_l_ecran_du_decompte_egale_les_listes_du_serveur() {
    use kesh_api::services::formulaire_tva::cle_du_titre_d_avertissement;
    use kesh_core::accounting::vat_codes::CHIFFRES_COUVERTS;
    use kesh_core::accounting::vat_form::{
        CHIFFRE_AUTRES_FONDS, CHIFFRE_AVOIR, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
        CHIFFRE_DEDUCTIONS, CHIFFRE_IMPOT_DU, CHIFFRE_PREALABLE_CHARGES, CHIFFRE_SUBVENTIONS,
        CHIFFRES_DU_FORMULAIRE, CodeAvertissementFormulaire, MotifFormulaireIndisponible,
    };
    use kesh_report::{CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE};
    use std::collections::BTreeSet;

    let source = lire(TABLE_DU_FORMULAIRE_TVA);
    let mut ecarts = Vec::new();

    // (e) — la table des totaux.
    let boites = cles_et_suffixes(&source, "export const VAT_FORM_BOX_LABELS")
        .unwrap_or_else(|e| panic!("{TABLE_DU_FORMULAIRE_TVA} : {e}"));
    assert!(!boites.is_empty());
    let mut attendues: BTreeSet<String> = CHIFFRES_DU_FORMULAIRE
        .iter()
        .filter(|c| !CHIFFRES_COUVERTS.contains(c))
        .map(|c| c.to_string())
        .collect();
    attendues.insert(CHIFFRE_TOTAL_IMPOT_DU.to_string());
    attendues.insert(CHIFFRE_TOTAL_IMPOT_PREALABLE.to_string());
    let table: BTreeSet<String> = boites.iter().map(|(c, _)| c.clone()).collect();
    assert_eq!(table.len(), boites.len(), "clé en double : {boites:?}");
    for c in attendues.difference(&table) {
        ecarts.push(format!("VAT_FORM_BOX_LABELS : chiffre sans libellé {c}"));
    }
    for c in table.difference(&attendues) {
        ecarts.push(format!("VAT_FORM_BOX_LABELS : libellé sans chiffre {c}"));
    }
    for (c, s) in &boites {
        if c != s {
            ecarts.push(format!("VAT_FORM_BOX_LABELS : {c} porte le suffixe {s}"));
        }
    }

    // (e) — les constantes de structure.
    for (nom, attendu) in [
        ("VAT_FORM_BOX_TAX_DUE", CHIFFRE_TOTAL_IMPOT_DU),
        ("VAT_FORM_BOX_INPUT_TAX", CHIFFRE_TOTAL_IMPOT_PREALABLE),
        ("VAT_FORM_BOX_PAYABLE", CHIFFRE_IMPOT_DU),
        ("VAT_FORM_BOX_CREDIT", CHIFFRE_AVOIR),
        ("VAT_FORM_TAX_SECTION_FIRST_BOX", CHIFFRE_PREALABLE_CHARGES),
        // Story 86-5b : le 415, chiffre du bloc « Crédit d'impôt » d'une méthode simple.
        (
            "VAT_FORM_BOX_INPUT_TAX_CORRECTION",
            kesh_core::accounting::vat_form::CHIFFRE_CORRECTION_PREALABLE,
        ),
    ] {
        match constante_entiere(&source, &format!("export const {nom}")) {
            Ok(v) if v == i64::from(attendu) => {}
            Ok(v) => ecarts.push(format!("{nom} vaut {v}, attendu {attendu}")),
            Err(e) => panic!("{TABLE_DU_FORMULAIRE_TVA} : {e}"),
        }
    }
    for (nom, attendu) in [
        (
            "VAT_FORM_OTHER_FLOWS_BOXES",
            vec![CHIFFRE_SUBVENTIONS, CHIFFRE_AUTRES_FONDS],
        ),
        (
            "VAT_FORM_TOTAL_BOXES",
            vec![
                CHIFFRE_DEDUCTIONS,
                CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
                CHIFFRE_IMPOT_DU,
                CHIFFRE_AVOIR,
            ],
        ),
    ] {
        let lue = liste_sur_une_ligne(&source, &format!("export const {nom}"))
            .unwrap_or_else(|e| panic!("{TABLE_DU_FORMULAIRE_TVA} : {e}"));
        let attendu: Vec<String> = attendu.iter().map(u16::to_string).collect();
        if lue != attendu {
            ecarts.push(format!("{nom} vaut {lue:?}, attendu {attendu:?}"));
        }
    }

    // (f) — les avertissements.
    let avertissements = cles_et_suffixes(&source, "export const VAT_FORM_WARNING_LABELS")
        .unwrap_or_else(|e| panic!("{TABLE_DU_FORMULAIRE_TVA} : {e}"));
    assert!(!avertissements.is_empty() && !CodeAvertissementFormulaire::ALL.is_empty());
    let serveur: Vec<&str> = CodeAvertissementFormulaire::ALL
        .iter()
        .map(|c| c.as_str())
        .collect();
    let ecran: Vec<&str> = avertissements.iter().map(|(c, _)| c.as_str()).collect();
    if ecran != serveur {
        ecarts.push(format!(
            "VAT_FORM_WARNING_LABELS : codes {ecran:?}, attendus (ordre de ALL) {serveur:?}"
        ));
    }
    for (code, suffixe) in &avertissements {
        let cle = cle_du_titre_d_avertissement(code);
        if cle != format!("vat-form-warning-{suffixe}") {
            ecarts.push(format!("{code} : suffixe {suffixe}, titre attendu {cle}"));
        }
    }

    // (f) — les motifs d'indisponibilité, et leurs clés dans les quatre catalogues.
    let motifs = cles_et_suffixes(&source, "export const VAT_FORM_UNAVAILABLE_LABELS")
        .unwrap_or_else(|e| panic!("{TABLE_DU_FORMULAIRE_TVA} : {e}"));
    assert!(!motifs.is_empty());
    let serveur: BTreeSet<&str> = MotifFormulaireIndisponible::ALL
        .iter()
        .map(|m| m.as_str())
        .collect();
    let ecran: BTreeSet<&str> = motifs.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(ecran.len(), motifs.len(), "motif en double : {motifs:?}");
    for m in serveur.difference(&ecran) {
        ecarts.push(format!(
            "VAT_FORM_UNAVAILABLE_LABELS : motif sans libellé {m}"
        ));
    }
    for m in ecran.difference(&serveur) {
        ecarts.push(format!(
            "VAT_FORM_UNAVAILABLE_LABELS : libellé sans motif {m}"
        ));
    }
    for (motif, suffixe) in &motifs {
        if *suffixe != motif.replace('_', "-") {
            ecarts.push(format!("{motif} : suffixe {suffixe}"));
        }
        let cle = format!("vat-form-unavailable-{suffixe}");
        for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
            if !catalogue(locale).contains_key(&cle) {
                ecarts.push(format!("{locale} : clé {cle} absente"));
            }
        }
    }

    assert!(
        ecarts.is_empty(),
        "G33 (e)(f) — écarts :\n  - {}",
        ecarts.join("\n  - ")
    );
}

/// Les libellés des listes fermées de la concordance (Story 83-3b, AC-12).
const TABLE_DE_LA_CONCORDANCE_TVA: &str =
    "frontend/src/lib/features/vat-form/vat-concordance-labels.ts";

/// Les trois familles de G33 (g) : (déclaration de la table, préfixe des clés, valeurs du serveur
/// dans l'ordre de leur `ALL`, lues de `kesh-core`).
fn familles_de_la_concordance() -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    use kesh_core::accounting::vat_concordance::{
        GenreEcartConcordance, MotifNonCompte, StatutConcordance,
    };
    vec![
        (
            "export const CONCORDANCE_KIND_LABELS",
            "vat-form-concordance-kind-",
            GenreEcartConcordance::ALL
                .iter()
                .map(|v| v.as_str())
                .collect(),
        ),
        (
            "export const CONCORDANCE_REASON_LABELS",
            "vat-form-concordance-reason-",
            MotifNonCompte::ALL.iter().map(|v| v.as_str()).collect(),
        ),
        (
            "export const CONCORDANCE_STATUS_LABELS",
            "vat-form-concordance-status-",
            StatutConcordance::ALL.iter().map(|v| v.as_str()).collect(),
        ),
    ]
}

/// Les écarts de G33 (g) d'une source TypeScript et de catalogues donnés (fonction pure, pour la
/// sonde négative) : chaque table égale sa liste fermée, dans les deux sens ; chaque suffixe est la
/// valeur en minuscules, `_` → `-` (règle de nommage écrite une fois) ; chaque clé dérivée est dans
/// chaque catalogue ; aucune clé de la famille n'est orpheline. Une table illisible est un écart.
fn ecarts_g33_g(source: &str, catalogues: &[(&str, HashMap<String, String>)]) -> Vec<String> {
    use std::collections::BTreeSet;
    let mut ecarts = Vec::new();
    for (table, prefixe, serveur) in familles_de_la_concordance() {
        assert!(!serveur.is_empty(), "{table} : liste du serveur vide");
        let entrees = match cles_et_suffixes(source, table) {
            Ok(e) => e,
            Err(e) => {
                ecarts.push(format!("{table} : {e}"));
                continue;
            }
        };
        let ecran: BTreeSet<&str> = entrees.iter().map(|(c, _)| c.as_str()).collect();
        let attendu: BTreeSet<&str> = serveur.iter().copied().collect();
        if ecran.len() != entrees.len() {
            ecarts.push(format!("{table} : valeur en double"));
        }
        for v in attendu.difference(&ecran) {
            ecarts.push(format!("{table} : valeur du serveur sans libellé {v}"));
        }
        for v in ecran.difference(&attendu) {
            ecarts.push(format!("{table} : libellé sans valeur du serveur {v}"));
        }
        let cles: BTreeSet<String> = serveur
            .iter()
            .map(|v| format!("{prefixe}{}", v.to_lowercase().replace('_', "-")))
            .collect();
        for (valeur, suffixe) in &entrees {
            let derive = valeur.to_lowercase().replace('_', "-");
            if *suffixe != derive {
                ecarts.push(format!(
                    "{table} : {valeur} porte le suffixe {suffixe}, attendu {derive}"
                ));
            }
        }
        for (locale, cat) in catalogues {
            for cle in &cles {
                if !cat.contains_key(cle) {
                    ecarts.push(format!("{locale} : clé {cle} absente"));
                }
            }
            for cle in cat.keys() {
                if cle.starts_with(prefixe) && !cles.contains(cle) {
                    ecarts.push(format!("{locale} : clé orpheline {cle}"));
                }
            }
        }
    }
    ecarts
}

/// **G33** (g) — Story 83-3b, AC-12 : les tables `CONCORDANCE_KIND_LABELS`,
/// `CONCORDANCE_REASON_LABELS` et `CONCORDANCE_STATUS_LABELS` (`vat-concordance-labels.ts`)
/// égalent `GenreEcartConcordance::ALL`, `MotifNonCompte::ALL` et `StatutConcordance::ALL`
/// (formes JSON, `as_str`), dans les deux sens ; les clés `vat-form-concordance-kind-<valeur>`,
/// `…-reason-<valeur>`, `…-status-<valeur>` (valeur en minuscules, `_` → `-`) sont dans les quatre
/// catalogues, sans clé orpheline. Assertion positive adossée : tables et listes non vides.
#[test]
fn g33_les_tables_de_la_concordance_egalent_les_listes_fermees_du_serveur() {
    let source = lire(TABLE_DE_LA_CONCORDANCE_TVA);
    let catalogues: Vec<(&str, HashMap<String, String>)> = ["fr-CH", "de-CH", "it-CH", "en-CH"]
        .into_iter()
        .map(|l| (l, catalogue(l)))
        .collect();
    for (table, _, _) in familles_de_la_concordance() {
        let n = cles_et_suffixes(&source, table)
            .unwrap_or_else(|e| panic!("{TABLE_DE_LA_CONCORDANCE_TVA} : {e}"))
            .len();
        assert!(n > 0, "{table} vide");
    }
    let ecarts = ecarts_g33_g(&source, &catalogues);
    assert!(
        ecarts.is_empty(),
        "G33 (g) — écarts :\n  - {}",
        ecarts.join("\n  - ")
    );
}

// ---------------------------------------------------------------------------
// G34 — les messages du fichier XML du décompte (Story 83-5b, AC-9)
// ---------------------------------------------------------------------------

/// **G34** — voir le tableau d'en-tête. Les constatations de la crate sont
/// **provoquées** (`common/constats_xml.rs`), non recopiées : la garde lit leurs
/// valeurs rendues. Assertion positive adossée : inventaire clos des codes et
/// des couples (code, règle), catalogues lus.
#[test]
fn g34_les_messages_du_fichier_xml_dans_les_quatre_catalogues() {
    use kesh_api::services::vat_xml::{
        CodeKesh, PREFIXE_DES_CLES, cle_de_kesh, cle_de_regle, cle_de_repli_de_la_crate,
    };
    use std::collections::{BTreeMap, BTreeSet};

    let provoquees = constats_xml::constatations_provoquees();
    assert!(!provoquees.is_empty());

    // (c) Inventaire clos des codes et des couples provoqués.
    let codes: BTreeSet<usize> = provoquees
        .iter()
        .map(|(_, f)| constats_xml::rang(f.code))
        .collect();
    for code in constats_xml::TOUS_LES_CODES {
        let exempte = constats_xml::CODES_EXEMPTES.contains(&code);
        assert_eq!(
            codes.contains(&constats_xml::rang(code)),
            !exempte,
            "G34 (c) : {code} {} provoqué",
            if exempte {
                "ne doit pas être"
            } else {
                "doit être"
            }
        );
    }
    let couples: BTreeSet<(usize, String)> = provoquees
        .iter()
        .filter_map(|(_, f)| {
            constats_xml::regle(f).map(|r| (constats_xml::rang(f.code), r.to_string()))
        })
        .collect();
    let releve: BTreeSet<(usize, String)> = constats_xml::COUPLES_DE_LA_CRATE
        .iter()
        .map(|(c, r)| (constats_xml::rang(*c), r.to_string()))
        .collect();
    assert_eq!(
        couples, releve,
        "G34 (c) : couples (code, règle) provoqués = relevé"
    );
    // Le relevé n'est pas recopié de confiance (revue P1 83-5b, L2) : les valeurs de
    // `rule` écrites au source de la crate — `.with("rule", "…")` — sont, une à une,
    // celles du relevé. Une règle ajoutée à la crate rougit ici, sans qu'aucun
    // côté de l'égalité ci-dessus ne l'ait vue.
    let mut du_source: BTreeSet<String> = BTreeSet::new();
    let motif = regex::Regex::new(r#"\.with\(\s*"rule",\s*"([A-Za-z0-9_]+)"\s*\)"#).unwrap();
    let dossier = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-vat/src");
    for entree in std::fs::read_dir(&dossier).expect("sources de kesh-vat") {
        let chemin = entree.unwrap().path();
        if chemin.extension().is_some_and(|e| e == "rs") {
            let source = std::fs::read_to_string(&chemin).unwrap();
            du_source.extend(motif.captures_iter(&source).map(|c| c[1].to_string()));
        }
    }
    let regles_du_releve: BTreeSet<String> = constats_xml::COUPLES_DE_LA_CRATE
        .iter()
        .map(|(_, r)| (*r).to_string())
        .collect();
    assert!(!du_source.is_empty(), "G34 (c) : montage, aucune règle lue");
    assert_eq!(
        du_source, regles_du_releve,
        "G34 (c) : règles du source de la crate = relevé"
    );

    // Les valeurs communes de chaque code, sur toutes ses constatations provoquées.
    let mut communes: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    for (_, f) in &provoquees {
        let noms: BTreeSet<String> = f.params.iter().map(|(n, _)| (*n).to_string()).collect();
        communes
            .entry(constats_xml::rang(f.code))
            .and_modify(|c| *c = c.intersection(&noms).cloned().collect())
            .or_insert(noms);
    }

    // Les clés attendues : repli de chaque code de la crate, règles relevées, Kesh.
    let mut attendues: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for code in constats_xml::TOUS_LES_CODES {
        let admises = communes
            .get(&constats_xml::rang(code))
            .cloned()
            .unwrap_or_default();
        attendues.insert(cle_de_repli_de_la_crate(code).to_string(), admises);
    }
    for (_, f) in &provoquees {
        if let Some(r) = constats_xml::regle(f) {
            let noms: BTreeSet<String> = f.params.iter().map(|(n, _)| (*n).to_string()).collect();
            let cle = cle_de_regle(cle_de_repli_de_la_crate(f.code), r);
            attendues
                .entry(cle)
                .and_modify(|a| *a = a.intersection(&noms).cloned().collect())
                .or_insert(noms);
        }
    }
    for code in CodeKesh::ALL {
        attendues.insert(
            cle_de_kesh(code),
            code.params().iter().map(|p| (*p).to_string()).collect(),
        );
    }
    assert_eq!(
        attendues.len(),
        constats_xml::TOUS_LES_CODES.len()
            + constats_xml::COUPLES_DE_LA_CRATE.len()
            + CodeKesh::ALL.len(),
        "G34 : clés distinctes"
    );
    let sans_variable = [
        "error-vat-xml-submission-type-not-served",
        "error-vat-xml-form-not-fileable",
        "error-vat-xml-rejected",
        "vat-xml-filename-corrective",
    ];

    let mut ecarts = Vec::new();
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let cat = catalogue(locale);
        // (a) et (b)
        for (cle, admises) in &attendues {
            match cat.get(cle) {
                None => ecarts.push(format!("{locale} : clé {cle} absente")),
                Some(v) => {
                    for var in variables_fluent(v) {
                        if !admises.contains(&var) {
                            ecarts.push(format!(
                                "{locale} : {cle} emploie ${var}, absente des valeurs {admises:?}"
                            ));
                        }
                    }
                }
            }
        }
        // (d)
        for cle in cat.keys() {
            if cle.starts_with(PREFIXE_DES_CLES) && !attendues.contains_key(cle) {
                ecarts.push(format!("{locale} : clé orpheline {cle}"));
            }
        }
        // (e)
        for cle in sans_variable {
            match cat.get(cle) {
                None => ecarts.push(format!("{locale} : clé {cle} absente")),
                Some(v) if !variables_fluent(v).is_empty() => {
                    ecarts.push(format!("{locale} : {cle} porte une variable"))
                }
                Some(_) => {}
            }
        }
    }
    assert!(
        ecarts.is_empty(),
        "G34 — écarts :\n  - {}",
        ecarts.join("\n  - ")
    );
}

/// Sonde négative de G33 (g) : une valeur retirée de la table, une valeur inventée, un suffixe
/// faux, une clé absente d'un catalogue et une clé orpheline rougissent chacun.
#[test]
fn g33_g_sonde_negative() {
    let source = lire(TABLE_DE_LA_CONCORDANCE_TVA);
    let cat = || vec![("fr-CH", catalogue("fr-CH"))];
    assert!(ecarts_g33_g(&source, &cat()).is_empty());

    let sans_un_genre: String = source
        .lines()
        .filter(|l| !l.trim_start().starts_with("TAX_LINE_ON_OTHER_SIDE:"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        ecarts_g33_g(&sans_un_genre, &cat())
            .iter()
            .any(|e| e.contains("sans libellé TAX_LINE_ON_OTHER_SIDE"))
    );
    let invente = source.replacen(
        "\tbase_role: [",
        "\tnew_reason: ['new-reason', 'x'],\n\tbase_role: [",
        1,
    );
    assert!(
        ecarts_g33_g(&invente, &cat())
            .iter()
            .any(|e| e.contains("sans valeur du serveur new_reason"))
    );
    let suffixe_faux = source.replacen("['balanced',", "['equilibre',", 1);
    assert!(
        ecarts_g33_g(&suffixe_faux, &cat())
            .iter()
            .any(|e| e.contains("suffixe equilibre"))
    );
    let mut ampute = catalogue("fr-CH");
    ampute.remove("vat-form-concordance-status-balanced");
    ampute.insert("vat-form-concordance-kind-orpheline".into(), "x".into());
    let e = ecarts_g33_g(&source, &[("fr-CH", ampute)]);
    assert!(
        e.iter()
            .any(|x| x.contains("clé vat-form-concordance-status-balanced absente"))
    );
    assert!(
        e.iter()
            .any(|x| x.contains("orpheline vat-form-concordance-kind-orpheline"))
    );
}

/// G34 — témoin : une clé dont la variable n'est pas une valeur de la
/// constatation est vue (la garde n'est pas vraie par construction).
#[test]
fn g34_temoin_une_variable_hors_des_valeurs_est_vue() {
    assert_eq!(
        variables_fluent("Taux de { $rate } % ({ $inconnue })"),
        vec!["inconnue".to_string(), "rate".to_string()]
    );
    let provoquees = constats_xml::constatations_provoquees();
    let taux = provoquees
        .iter()
        .find(|(_, f)| f.code == kesh_vat::FindingCode::Tva0007)
        .expect("TVA-0007 provoqué");
    assert!(taux.1.params.iter().any(|(n, _)| *n == "rate"));
    assert!(!taux.1.params.iter().any(|(n, _)| *n == "inconnue"));
}

/// Motif A de **G35** (#1864) : le mot « exercice » suivi d'un guillemet ouvrant puis d'une
/// variable — `{ $name }` (Fluent), `{fiscal_year_name}` (Rust), `${x.name}` (gabarit JS). `\s`
/// couvre un retour à la ligne d'une valeur Fluent.
static G35_MOT_COLLE_AU_NOM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)exercices?\s*«\s*\$?\{").unwrap());

/// Motif B de **G35** : le nom d'un exercice sans guillemets (`exercice postérieur { $name }`).
static G35_NOM_SANS_GUILLEMETS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)exercices?\s+(postérieur\s+)?\$?\{\s*\$?[A-Za-z_.]*name").unwrap()
});

/// Les sites d'un texte où le mot « exercice » redouble un nom d'exercice, avec leur ligne.
/// `avec_b` ajoute le motif B (le catalogue ; non `errors.rs`, dont deux `#[error]` sont des
/// textes de journal et qui n'a pas de nom sans guillemets).
fn g35_sites(texte: &str, avec_b: bool) -> Vec<String> {
    let mut sites = Vec::new();
    let motifs: Vec<(&str, &Regex)> = if avec_b {
        vec![
            ("A", &*G35_MOT_COLLE_AU_NOM),
            ("B", &*G35_NOM_SANS_GUILLEMETS),
        ]
    } else {
        vec![("A", &*G35_MOT_COLLE_AU_NOM)]
    };
    for (nom, motif) in motifs {
        for m in motif.find_iter(texte) {
            let ligne = texte[..m.start()].matches('\n').count() + 1;
            sites.push(format!("motif {nom} :{ligne} « {} »", m.as_str()));
        }
    }
    sites
}

/// `errors.rs` sans les lignes `#[error(` (textes de journal, jamais montrés), lignes
/// conservées vides pour que les numéros restent justes.
fn g35_sans_lignes_error(texte: &str) -> String {
    texte
        .lines()
        .map(|l| if l.contains("#[error(") { "" } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}

/// **G35** (#1864 ; G31 dans `main`, renumérotée à la fusion de la v0.26.0 dans la release des Epics 81 à 83, G31 à G34 y étant déjà prises) — le nom d'un exercice se cite seul entre guillemets : « dans « Exercice
/// 2026 » », jamais « dans l'exercice Exercice 2026 ».
///
/// Anti-test-muet : sondes positives (une par forme) et négatives (les formes admises) sur des
/// textes fabriqués, puis un plancher de lecture (nombre de clés du catalogue, de lignes de
/// `errors.rs`) en borne `>=`. Son pendant frontend est
/// `frontend/src/lib/shared/exercice-en-double.test.ts`.
#[test]
fn g35_le_mot_exercice_ne_redouble_pas_le_nom() {
    // Sondes positives : la garde rougit sur chaque forme.
    for rouge in [
        "dans l'exercice « { $name } »",
        "dans l’exercice «{ $name }»",
        "dans l'exercice\n« { $name } »",
        "sera passée dans l'exercice « {fiscal_year_name} »",
        "dans l'exercice « ${x.name} »",
        "Les exercices « { $name } »",
    ] {
        assert!(
            !g35_sites(rouge, false).is_empty(),
            "motif A muet : {rouge}"
        );
    }
    assert!(
        !g35_sites("L’exercice postérieur { $name } est clôturé", true).is_empty(),
        "motif B muet"
    );
    assert!(
        g35_sites("L’exercice postérieur { $name } est clôturé", false).is_empty(),
        "motif B seul : errors.rs ne le lit pas"
    );
    // Sondes négatives : la garde reste verte.
    for verte in [
        "l'exercice suivant, « { $name } »",
        "Le premier exercice, « { $name } », est clôturé",
        "Exercice { $years }",
        "(partie de l'exercice { $fiscalYear })",
        "(partie de « { $name } »)",
        "Solde d'ouverture de « { $name } »",
        "« { $name } », postérieur, est clôturé",
    ] {
        assert!(g35_sites(verte, true).is_empty(), "faux positif : {verte}");
    }
    // `#[error(` n'est pas lu.
    assert!(
        g35_sites(
            &g35_sans_lignes_error(
                "#[error(\"Aucun exercice ne suit l'exercice « {x} »\")]\nfn a() {}"
            ),
            false
        )
        .is_empty()
    );

    // Le catalogue `fr-CH` : motifs A et B.
    let catalogue = lire("crates/kesh-i18n/locales/fr-CH/messages.ftl");
    let cles = Regex::new(r"(?m)^[a-zA-Z][\w-]* =")
        .unwrap()
        .find_iter(&catalogue)
        .count();
    assert!(cles >= 4500, "catalogue lu à vide ? {cles} clés");
    let sites = g35_sites(&catalogue, true);
    assert!(sites.is_empty(), "catalogue fr-CH : {sites:#?}");

    // Les replis de `errors.rs` : motif A, hors `#[error(`.
    let errors = lire("crates/kesh-api/src/errors.rs");
    assert!(
        errors.lines().count() >= 6000,
        "errors.rs lu à vide ? {} lignes",
        errors.lines().count()
    );
    let sites = g35_sites(&g35_sans_lignes_error(&errors), false);
    assert!(sites.is_empty(), "errors.rs : {sites:#?}");
}

/// **Story 70-1b-1** (AC-13) — la page d'export nomme les prix datés des articles dans les
/// quatre langues, et son repli est le texte du catalogue français. Le nombre de tables,
/// lui, relève de G37.
#[test]
fn la_page_d_export_nomme_les_prix_dates() {
    for (locale, attendu) in [
        ("fr-CH", "prix datés"),
        ("de-CH", "datierte Preise"),
        ("it-CH", "prezzi datati"),
        ("en-CH", "dated prices"),
    ] {
        let cat = catalogue(locale);
        let texte = &cat["export-global-content-includes"];
        assert!(texte.contains(attendu), "{locale} : {texte}");
    }
    let page = lire("frontend/src/routes/(app)/export/+page.svelte");
    let fr = &catalogue("fr-CH")["export-global-content-includes"];
    assert!(
        page.contains(fr.as_str()),
        "le repli de la page n'est pas le texte fr-CH"
    );
}

/// **Story 102-2** (#1924) — les six refus « compte non désigné » (arrondi, escompte,
/// frais bancaires, pertes sur créances) s'adressent à un Comptable, qui n'ouvre pas
/// *Administration → Facturation* : chaque texte, dans les quatre locales, nomme
/// l'administrateur, garde le nom de la page et ne dit plus de « choisir » soi-même.
///
/// Liste close des six clés ; la forme impérative ancienne est interdite par locale
/// (une locale qui garde « administrateur » en plus de l'ordre ne passe pas).
#[test]
fn les_six_refus_de_compte_non_designe_renvoient_a_l_administrateur() {
    refus_de_compte_designe_renvoient_a_l_administrateur(&[
        "error-rounding-account-not-configured",
        "error-rounding-account-not-configured-issuance",
        "error-write-off-account-not-configured-discount",
        "error-write-off-account-not-configured-bank-fees",
        "error-write-off-account-not-configured-bad-debt",
        "error-write-off-account-not-configured-rounding",
    ]);
}

/// Story 85-7a (revue de code P1, M2) — les deux refus « compte de TVA d'achat au
/// mauvais rôle » (`SUPPLIER_VAT_ACCOUNT_INVALID`) suivent la règle #1924 : la
/// validation d'une facture fournisseur est ouverte au Comptable, la désignation
/// des comptes à l'administrateur.
#[test]
fn les_refus_de_role_du_compte_de_tva_d_achat_renvoient_a_l_administrateur() {
    refus_de_compte_designe_renvoient_a_l_administrateur(&[
        "error-supplier-vat-account-invalid-recoverable",
        "error-supplier-vat-account-invalid-payable",
    ]);
    // Aucun impératif adressé à l'utilisateur dans les quatre locales.
    for (locale, interdit) in [
        ("fr-CH", "désignez"),
        ("de-CH", "Bestimmen Sie"),
        ("it-CH", "designi "),
        ("en-CH", ": designate"),
    ] {
        let cat = catalogue(locale);
        for cle in [
            "error-supplier-vat-account-invalid-recoverable",
            "error-supplier-vat-account-invalid-payable",
        ] {
            let valeur = cat.get(cle).expect("clé présente");
            assert!(!valeur.contains(interdit), "{locale} {cle} : {valeur}");
            assert!(
                valeur.contains("{ $account }"),
                "{locale} {cle} : compte non nommé"
            );
        }
    }
}

/// Story 85-7a (AC-14, revue de code P1, L2) — les messages neufs des factures
/// fournisseur codées existent dans les quatre locales, avec leurs variables.
#[test]
fn les_messages_des_factures_fournisseur_codees_sont_dans_les_quatre_locales() {
    const CLES: [(&str, &[&str]); 9] = [
        ("error-supplier-line-vat-not-below-gross", &["{ $line }"]),
        ("error-supplier-line-vat-not-allowed", &["{ $line }"]),
        (
            "error-supplier-line-no-input-tax-carries-vat",
            &["{ $line }"],
        ),
        ("error-supplier-line-field", &["{ $line }", "{ $field }"]),
        ("error-supplier-line-vat-code-kind", &["{ $line }"]),
        (
            "error-vat-acquisition-rate-missing",
            &["{ $line }", "{ $date }"],
        ),
        (
            "error-supplier-vat-account-invalid-recoverable",
            &["{ $account }"],
        ),
        (
            "error-supplier-vat-account-invalid-payable",
            &["{ $account }"],
        ),
        (
            "error-supplier-amount-mismatch",
            &["{ $actual }", "{ $expected }"],
        ),
    ];
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let cat = catalogue(locale);
        for (cle, variables) in CLES {
            let valeur = cat
                .get(cle)
                .unwrap_or_else(|| panic!("{locale} : clé {cle} absente"));
            for v in variables {
                assert!(valeur.contains(v), "{locale} {cle} : {v} manque : {valeur}");
            }
        }
    }
}

/// La règle #1924 sur une liste close de clés : l'administrateur et la page nommés,
/// la forme impérative ancienne interdite, dans les quatre locales.
fn refus_de_compte_designe_renvoient_a_l_administrateur(cles: &[&str]) {
    // (locale, mot de l'administrateur, nom de la page, formes impératives interdites)
    const LOCALES: [(&str, &str, &str, &[&str]); 4] = [
        (
            "fr-CH",
            "administrateur",
            "Administration → Facturation",
            &["choisissez-en"],
        ),
        (
            "de-CH",
            "Administrator",
            "Administration → Fakturierung",
            &["Wählen Sie"],
        ),
        (
            "it-CH",
            "amministratore",
            "Amministrazione → Fatturazione",
            &["sceglierne", "sceglietene"],
        ),
        (
            "en-CH",
            "administrator",
            "Administration → Invoicing",
            &["choose one"],
        ),
    ];
    for (locale, admin, page, interdits) in LOCALES {
        let cat = catalogue(locale);
        for &cle in cles {
            let valeur = cat
                .get(cle)
                .unwrap_or_else(|| panic!("{locale} : clé {cle} absente"));
            assert!(
                valeur.contains(admin),
                "{locale} {cle} : le mot « {admin} » manque : {valeur}"
            );
            assert!(
                valeur.contains(page),
                "{locale} {cle} : la page « {page} » manque : {valeur}"
            );
            for interdit in interdits {
                assert!(
                    !valeur.contains(interdit),
                    "{locale} {cle} : forme impérative « {interdit} » : {valeur}"
                );
            }
        }
    }
}

/// **Intégration de `main` (#1924) dans l'epic TVA-4b** — le refus d'arrondi de
/// l'écriture de décompte (`error-vat-settlement-rounding-account-missing`) suit la même
/// règle que les six refus ci-dessus : le Comptable choisit le compte dans le dialogue, ou
/// renvoie à l'administrateur la désignation du compte de différences d'arrondi, qu'il ne
/// peut pas ouvrir lui-même (*Administration → Facturation*). Les quatre locales et le
/// repli Rust (identique au français) sont lus ; l'ancienne forme (« désignez … dans les
/// réglages de facturation ») est interdite.
#[test]
fn le_refus_d_arrondi_du_decompte_renvoie_a_l_administrateur() {
    const CLE: &str = "error-vat-settlement-rounding-account-missing";
    // (locale, mot de l'administrateur, nom de la page, formes de l'ancien texte interdites)
    const LOCALES: [(&str, &str, &str, &[&str]); 4] = [
        (
            "fr-CH",
            "administrateur",
            "Administration → Facturation",
            &["désignez", "réglages de facturation"],
        ),
        (
            "de-CH",
            "Administrator",
            "Administration → Fakturierung",
            &["bestimmen Sie", "Rechnungseinstellungen"],
        ),
        (
            "it-CH",
            "amministratore",
            "Amministrazione → Fatturazione",
            &["designa il", "impostazioni di fatturazione"],
        ),
        (
            "en-CH",
            "administrator",
            "Administration → Invoicing",
            &["or designate", "invoicing settings"],
        ),
    ];
    for (locale, admin, page, interdits) in LOCALES {
        let valeur = catalogue(locale)
            .get(CLE)
            .unwrap_or_else(|| panic!("{locale} : clé {CLE} absente"))
            .clone();
        assert!(
            valeur.contains(admin),
            "{locale} : le mot « {admin} » manque : {valeur}"
        );
        assert!(
            valeur.contains(page),
            "{locale} : la page « {page} » manque : {valeur}"
        );
        for interdit in interdits {
            assert!(
                !valeur.contains(interdit),
                "{locale} : forme de l'ancien texte « {interdit} » : {valeur}"
            );
        }
    }
    // Le repli Rust répète le français mot pour mot.
    let fr = catalogue("fr-CH")[CLE].clone();
    let source = lire("crates/kesh-api/src/services/decompte_ecriture.rs");
    assert!(
        source.contains(&fr),
        "repli Rust de decompte_ecriture.rs différent du catalogue fr-CH : {fr}"
    );
}

// ---------------------------------------------------------------------------
// G36 — le manuel ne dit plus que Kesh « ne comptabilise pas » les frais de rappel (#1921)
// ---------------------------------------------------------------------------
//
// Kesh comptabilise les frais de rappel quand le client les paie (`facturation.tex`,
// `sec:frais-de-rappel`). Cette garde est **négative** : elle cherche, dans tous les chapitres
// des deux manuels, une ligne qui parle des frais de rappel (ou l'entrée de glossaire « Frais
// de rappel ») et qui dit « ne (les) comptabilise pas ». Elle ne voit pas d'autre tournure
// (angle mort assumé de la fiche 112-1).

/// Les lignes (numéro, texte) d'un chapitre qui disent que Kesh ne comptabilise pas les frais
/// de rappel.
fn g36_lignes_fausses(texte: &str) -> Vec<usize> {
    static NEGATION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bne (les )?comptabilise pas\b").unwrap());
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            let l = l.to_lowercase();
            (l.contains("frais de rappel") || l.contains("frais de relance"))
                && NEGATION.is_match(&l)
        })
        .map(|(i, _)| i + 1)
        .collect()
}

#[test]
fn g36_la_sonde_voit_la_phrase_fausse_et_epargne_la_vraie() {
    let faux = "\\keshterme{Frais de rappel}{Frais qu'un rappel réclame. Kesh ne les comptabilise pas.}{frais de relance}\n";
    assert_eq!(g36_lignes_fausses(faux), vec![1]);
    let faux2 = "Les frais de rappel : Kesh ne comptabilise pas ces frais.\n";
    assert_eq!(g36_lignes_fausses(faux2), vec![1]);
    let vrai = "\\keshterme{Frais de rappel}{Kesh les comptabilise quand le client les paie.}{frais de relance}\n";
    assert!(g36_lignes_fausses(vrai).is_empty());
    // Une autre notion qui n'est pas comptabilisée n'est pas visée.
    let autre = "Kesh ne comptabilise pas les acomptes reçus avant l'envoi.\n";
    assert!(g36_lignes_fausses(autre).is_empty());
}

#[test]
fn g36_aucun_chapitre_ne_dit_que_les_frais_de_rappel_ne_sont_pas_comptabilises() {
    let mut lus = 0;
    let mut erreurs = Vec::new();
    for (m, _) in manuel::MANUELS_COUPES {
        for nom in manuel::chapitres_de(m) {
            let f = format!("{}/{nom}.tex", manuel::dossier_chapitres(m));
            let texte = lire(&f);
            lus += 1;
            for n in g36_lignes_fausses(&texte) {
                erreurs.push(format!(
                    "{f}:{n} : « ne comptabilise pas » sur les frais de rappel"
                ));
            }
        }
    }
    assert!(lus > 20, "G36 : seulement {lus} chapitres lus");
    assert!(erreurs.is_empty(), "G36 : {erreurs:#?}");
}

/// Les nombres « N tables » ou « N fichiers CSV » d'un texte (quatre langues), avec
/// leur ligne : l'extracteur de [`g37_le_nombre_de_tables_de_l_export_suit_le_registre`].
///
/// Le nombre et son mot peuvent être séparés par tout blanc (retour à la ligne et
/// espaces insécables compris), un tilde (LaTeX) ou `&nbsp;` (HTML). **Angles morts
/// assumés** : un nombre écrit en toutes lettres, et « N fichiers », « N Dateien »,
/// « N file », « N files » sans le mot « CSV » (trop courants hors de l'export pour être
/// lus partout sans fausse alerte).
fn nombres_de_tables(texte: &str) -> Vec<(usize, usize)> {
    static MOTIF: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(\d+)(?:\s|~|&nbsp;)+(tables?|tabellen|tabelle|fichiers(?:\s|~|&nbsp;)+CSV|CSV-Dateien|file(?:\s|~|&nbsp;)+CSV|CSV(?:\s|~|&nbsp;)+files|CSV)\b",
        )
        .unwrap()
    });
    MOTIF
        .captures_iter(texte)
        .map(|c| {
            let debut = c.get(0).unwrap().start();
            let ligne = texte[..debut].matches('\n').count() + 1;
            (ligne, c[1].parse::<usize>().unwrap())
        })
        .collect()
}

/// **G37** — le nombre de tables que l'écran, le catalogue ou le manuel annoncent pour
/// l'export de souveraineté suit le registre [`TABLES_EXPORTEES`] du code. L'écran a dit
/// « 35 tables » quand l'export en écrivait 39 : le nombre écrit à la main ne suit pas
/// les fichiers qu'on ajoute. **Convention** : un texte sans nombre est admis, et c'est
/// la forme préférée ; un nombre écrit doit suivre le registre, et la garde le refuse
/// dès qu'il en diffère.
///
/// Lus : les valeurs `export-global-*` des quatre catalogues, la page de l'export
/// (replis et commentaires), le chapitre du manuel, le README et le site. **Limite
/// assumée** : le README et le site sont lus en entier, sans se borner aux phrases qui
/// parlent de l'export ; un « N tables » ou « N CSV » qui y parlerait d'autre chose
/// rougirait la garde, et se reformule alors (ou se reborne ici).
///
/// [`TABLES_EXPORTEES`]: kesh_api::exports::global::TABLES_EXPORTEES
#[test]
fn g37_le_nombre_de_tables_de_l_export_suit_le_registre() {
    let attendu = kesh_api::exports::global::TABLES_EXPORTEES.len();
    let mut textes: Vec<(String, String)> = Vec::new();
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let cat = catalogue(locale);
        let mut cles: Vec<_> = cat
            .keys()
            .filter(|k| k.starts_with("export-global"))
            .collect();
        cles.sort();
        assert!(
            cles.len() >= 3,
            "G37 : catalogue {locale} sans clés export-global"
        );
        for cle in cles {
            textes.push((format!("{locale}:{cle}"), cat[cle].clone()));
        }
    }
    for relatif in [
        "frontend/src/routes/(app)/export/+page.svelte",
        "docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex",
        "README.md",
    ] {
        textes.push((relatif.to_string(), lire(relatif)));
    }
    let site = fichiers_sous("website", &|n| n.ends_with(".html"));
    assert!(site.len() > 2, "G37 : site lu à vide");
    for chemin in site {
        let texte = std::fs::read_to_string(&chemin).unwrap();
        textes.push((chemin.display().to_string(), texte));
    }
    let ecarts: Vec<String> = textes
        .iter()
        .flat_map(|(nom, texte)| {
            nombres_de_tables(texte)
                .into_iter()
                .filter(|&(_, n)| n != attendu)
                .map(move |(ligne, n)| {
                    format!(
                        "{nom}:{ligne} annonce {n}, le registre en porte {attendu} \
                         (README et site lus en entier : si la phrase ne parle pas de l'export, \
                         la reformuler)"
                    )
                })
        })
        .collect();
    assert!(ecarts.is_empty(), "G37 : {ecarts:#?}");
}

/// Sonde de [`nombres_de_tables`] : chaque forme des quatre langues est vue, et un
/// nombre qui ne compte pas des tables ne l'est pas.
#[test]
fn sonde_des_nombres_de_tables() {
    let vus = |t: &str| {
        nombres_de_tables(t)
            .into_iter()
            .map(|(_, n)| n)
            .collect::<Vec<_>>()
    };
    assert_eq!(vus("L'export contient 35 tables : plan"), vec![35]);
    assert_eq!(vus("Der Export enthält 35 Tabellen:"), vec![35]);
    assert_eq!(vus("L'esportazione contiene 35 tabelle:"), vec![35]);
    assert_eq!(vus("The export contains 35 tables:"), vec![35]);
    assert_eq!(vus("(19 CSV + metadata.json)"), vec![19]);
    assert_eq!(vus("39 fichiers CSV et 2 CSV files"), vec![39, 2]);
    assert_eq!(vus("Der Export enthält 35 CSV-Dateien"), vec![35]);
    assert_eq!(vus("contiene 35 file CSV"), vec![35]);
    assert_eq!(vus("l'export contient\n35\ntables"), vec![35]);
    assert_eq!(
        vus("35~tables et 36&nbsp;CSV et 37\u{a0}Tabellen"),
        vec![35, 36, 37]
    );
    assert_eq!(nombres_de_tables("a\nb\n35 tables"), vec![(3, 35)]);
    assert!(vus("un fichier CSV par sorte de données, 35 lignes").is_empty());
}

/// **G38** (#1609, Story 115-6) — l'écran montre tels quels ces refus du serveur : ils
/// nomment le champ par son libellé visible, jamais par son nom d'API.
#[test]
fn les_refus_d_une_facture_externe_nomment_le_champ_de_l_ecran() {
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let cat = catalogue(locale);
        for (refus, libelles) in [
            ("number", &["number"][..]),
            ("number-sign", &["number"]),
            ("amounts", &["total", "vat"]),
            ("reference", &["reference"]),
        ] {
            let message = &cat[&format!("error-invoice-external-{refus}")];
            assert!(!message.contains("external."), "{locale}: {message}");
            for libelle in libelles {
                let vu = &cat[&format!("invoices-external-{libelle}")];
                assert!(message.contains(vu.as_str()), "{locale}: {vu} / {message}");
            }
        }
    }
}

/// Les fichiers qui nomment `ConnectInfo` hors commentaire, dans l'ordre des chemins.
fn fichiers_de_l_adresse_brute(sources: &[(String, String)]) -> Vec<&str> {
    sources
        .iter()
        .filter(|(_, texte)| {
            texte
                .lines()
                .any(|l| !l.trim_start().starts_with("//") && l.contains("ConnectInfo"))
        })
        .map(|(chemin, _)| chemin.as_str())
        .collect()
}

/// **G39** (#173) — une route qui a besoin de l'adresse du client la prend à
/// `AdresseClient` : derrière un proxy, l'adresse de la connexion est celle du proxy.
/// Le serveur MCP garde la sienne, son filtre ayant son propre réglage.
#[test]
fn g39_l_adresse_de_la_connexion_ne_se_lit_qu_a_un_endroit() {
    assert_eq!(
        fichiers_de_l_adresse_brute(&sources_kesh_api()),
        [
            "crates/kesh-api/src/mcp/transport.rs",
            "crates/kesh-api/src/middleware/adresse_client.rs",
            "crates/kesh-api/src/routes/mcp.rs",
        ],
        "prendre `AdresseClient` (`middleware/adresse_client.rs`), non `ConnectInfo`"
    );
    let sonde = [
        ("a.rs".to_string(), "/// `ConnectInfo`".to_string()),
        (
            "b.rs".to_string(),
            "    x: ConnectInfo<SocketAddr>,".to_string(),
        ),
    ];
    assert_eq!(fichiers_de_l_adresse_brute(&sonde), ["b.rs"]);
}
