//! Story 35-5a0 (#929, #1022, #907), D5 — **la garde de la date du jour**.
//!
//! Quatre familles de contrôles, en **listes closes à égalité stricte par fichier** sur
//! `crates/*/src/**/*.rs` et `crates/*/tests/**/*.rs` (ce fichier exclu nommément) : un fichier
//! absent d'une liste doit compter 0, un compte qui diffère du nombre écrit, dans un sens ou dans
//! l'autre, rougit.
//!
//! 1. **L'inventaire des sites non résolus** : les formes qui tirent la date du jour d'ailleurs que
//!    de l'horloge (`.date_naive(`, `UTC_DATE(`, `CURDATE(`…). L'unité est l'**occurrence**, après
//!    retrait des lignes `//` et réduction des blancs autour des `.` (une forme coupée sur
//!    plusieurs lignes est vue). La liste se ramène au compte réel à chaque conversion, comme un
//!    cliquet : la 35-5a, la 35-5b, la 35-5c l'éditent, dans cet ordre.
//! 2. **Le durcissement de la plomberie de test** : `KESH_TEST_INSTANT`, sa constante,
//!    `instant_de_test`, `horloge_depuis`, `horloge_de_test`, `new_for_tests`, `HorlogeFixe` ne
//!    sont nommés qu'aux endroits prévus — si bien que `main.rs` ne peut ni lire la variable ni
//!    fixer l'horloge —, `HorlogeSysteme` n'est construit qu'à deux endroits, et aucun helper de
//!    jour ne mémorise l'horloge.
//! 3. **L'horloge réelle d'un test** (remédiation de la revue P1 de la 35-5c, B2/E6) : l'heure
//!    réelle passée à `jour_suisse` ou à `HorlogeFixe` (`jour_suisse(Utc::now())`,
//!    `HorlogeFixe(chrono::Utc::now())`) rend un jour juste mais **sourd à `KESH_TEST_INSTANT`**,
//!    forme qu'aucune des deux familles ci-dessus ne voit. Liste close, à égalité stricte, sur le
//!    texte entier sans ses lignes `//` (une forme coupée est vue).
//! 4. **Le jour d'un instant enregistré** (Story 36-10, #1053, D5) : `DATE(` en SQL et `.date()`
//!    en Rust, sur `crates/*/src` — un instant UTC coupé à son jour UTC, la forme de
//!    `DATE(rmd.last_sent_at)` que la famille 1, qui ne lit que la date **du jour**, ne voyait pas.
//!    Liste close à égalité stricte ; ses angles morts sont écrits à `JOUR_D_UN_INSTANT`.
//!
//! 5. **La date du jour se lit avant le rejeu** (Story 94-5, #1105, D6) : aucune lecture de
//!    l'horloge du jour **dans la fermeture** d'un rejeu sur interblocage. Famille d'une autre
//!    nature (pas de liste close : un **plancher** du nombre d'appels vus, voir
//!    `PLANCHER_APPELS_DE_REJEU`), lue par `lexique` (masque : chaînes et commentaires blanchis,
//!    blocs de test retirés).
//!
//! **Angle mort assumé** (inventaire, famille 1) : un jour tiré d'une variable d'instant
//! (`let n = Utc::now().naive_utc(); n.date()`) n'est pas relevé par la famille 1 — `.date()` sur
//! tout récepteur y relèverait aussi les tests (une douzaine au 2026-11-15) ; **dans
//! `crates/*/src`, la famille 4 le relève** (Story 36-10), en liste close de trois sites. Il reste
//! non relevé dans `crates/*/tests`. Ne sont pas relevées non plus, faute d'usage au
//! dépôt le 2026-11-13 (revue P1, B3 : `git grep` sans résultat utile) : `Utc::now().date()`
//! (API dépréciée), `NaiveDate::from(… naive_utc())`, et en SQL `CAST(NOW() AS DATE)`,
//! `SYSDATE()`, `DATE_FORMAT(NOW(), …)`, une comparaison `… < NOW()` ; la première qui
//! apparaîtrait s'ajoute à `FORMES`. **Angle mort assumé** (durcissement) : un autre nom
//! de variable d'environnement, lu en production et converti à la main en instant passé à une
//! horloge écrite pour l'occasion ; la revue de `main.rs` et de `lib.rs` le voit. **Angle mort
//! assumé** (horloge réelle d'un test) : l'instant passé par une variable
//! (`let n = Utc::now(); jour_suisse(n)`), un alias (`use chrono::Utc as U;`,
//! `use kesh_core::horloge::jour_suisse as js;`), une fonction ou une macro enveloppe,
//! `SystemTime::now()` converti, une `impl Horloge` écrite pour l'occasion.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use regex::Regex;

#[path = "../../kesh-db/tests/lexique/mod.rs"]
mod lexique;

/// Ce fichier, exclu du balayage : ses motifs et ses sondes contiennent les formes.
const CE_FICHIER: &str = "kesh-api/tests/date_du_jour_garde.rs";

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn fichiers_rs(dir: &Path, v: &mut Vec<PathBuf>) {
    let Ok(entrees) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entrees {
        let p = e.unwrap().path();
        if p.is_dir() {
            fichiers_rs(&p, v);
        } else if p.extension().is_some_and(|x| x == "rs") {
            v.push(p);
        }
    }
}

/// Les sources balayées : (chemin relatif à `crates/`, texte), ce fichier exclu.
fn sources() -> Vec<(String, String)> {
    let racine = racine();
    let mut chemins = Vec::new();
    for c in std::fs::read_dir(&racine).unwrap() {
        let c = c.unwrap().path();
        if c.is_dir() {
            fichiers_rs(&c.join("src"), &mut chemins);
            fichiers_rs(&c.join("tests"), &mut chemins);
        }
    }
    let mut v: Vec<(String, String)> = chemins
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&racine)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, std::fs::read_to_string(&p).unwrap())
        })
        .filter(|(f, _)| f != CE_FICHIER)
        .collect();
    v.sort();
    assert!(
        v.len() >= 500,
        "balayage : {} fichiers lus, plancher 500 — chemin faux ?",
        v.len()
    );
    v
}

fn est_commentaire(ligne: &str) -> bool {
    ligne.trim_start().starts_with("//")
}

/// Le texte sans ses lignes `//` (`///`, `//!` compris).
fn sans_commentaires(texte: &str) -> String {
    texte
        .lines()
        .filter(|l| !est_commentaire(l))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Une expression compilée une fois pour tout le binaire (les sondes rebalaient les sources).
fn re(s: &str) -> Regex {
    static CACHE: LazyLock<Mutex<HashMap<String, Regex>>> = LazyLock::new(Default::default);
    CACHE
        .lock()
        .unwrap()
        .entry(s.to_string())
        .or_insert_with(|| Regex::new(s).unwrap())
        .clone()
}

// ---------------------------------------------------------------------------
// 1. L'inventaire des sites non résolus
// ---------------------------------------------------------------------------

/// Les formes relevées, en expressions bornées : Rust (casse respectée, tout récepteur), puis
/// SQL (casse ignorée).
const FORMES: &[&str] = &[
    r"\.date_naive\s*\(",
    r"\.naive_utc\s*\(\s*\)\s*\.\s*date\s*\(",
    r"\.naive_local\s*\(",
    r"\bUtc::today\b",
    r"\bLocal::",
    r"\bUtc::now\s*\(\s*\)\s*\.\s*(year|month|day|format)\s*\(",
    r"(?i)\bUTC_DATE\s*\(",
    r"(?i)\bCURDATE\s*\(",
    r"(?i)\bCURRENT_DATE\b",
    r"(?i)\bDATE\s*\(\s*(NOW|UTC_TIMESTAMP|CURRENT_TIMESTAMP)\b",
];

/// Le texte lu par l'inventaire : lignes `//` écartées, puis blancs réduits avant et après les
/// `.` — une chaîne de méthodes coupée sur plusieurs lignes se lit d'un tenant.
fn texte_inventaire(texte: &str) -> String {
    re(r"\s*\.\s*")
        .replace_all(&sans_commentaires(texte), ".")
        .into_owned()
}

fn occurrences_inventaire(texte: &str) -> usize {
    let t = texte_inventaire(texte);
    FORMES.iter().map(|f| re(f).find_iter(&t).count()).sum()
}

/// Les fichiers qui portent encore une forme, avec leur nombre d'occurrences.
fn inventaire(sources: &[(String, String)]) -> BTreeMap<String, usize> {
    sources
        .iter()
        .map(|(f, t)| (f.clone(), occurrences_inventaire(t)))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// `(fichier, nombre, story, motif)` — la liste close de l'inventaire.
type Exemption = (&'static str, usize, &'static str, &'static str);

/// La liste close, comptée **depuis l'exécution** de la garde (Story 35-5a0).
/// Entrées permanentes : `kesh-core/src/horloge.rs` (le `.date_naive()` du jour) et, dans
/// `admin.rs`, l'horodatage du nom de sauvegarde (un instant, non un jour). Le reste était la
/// dette que la 35-5a, la 35-5b et la 35-5c ont soldée (verdicts de la fiche 35-5a) : depuis
/// la 35-5c (D2), la liste ne porte plus que ces deux entrées, et tout autre fichier de `src`
/// et de `tests` compte 0.
const EXEMPTIONS: &[Exemption] = &[
    // --- Production (`src`)
    (
        "kesh-core/src/horloge.rs",
        1,
        "permanent",
        "le jour de l'instant, seul site admis",
    ),
    (
        "kesh-api/src/routes/admin.rs",
        // 2 → 1 : Story 35-5b, le nom daté de la sauvegarde lit l'horloge (site 9).
        1,
        "permanent",
        "horodatage `%Y%m%dT%H%M%S%3f` du nom de sauvegarde, un instant (#669)",
    ),
    (
        "kesh-import/src/paypal_api.rs",
        1,
        "38-12a",
        "la date d'une transaction de l'API PayPal, son instant ramené à l'heure de Zurich par l'appelant (`heure_suisse`) — la date d'un mouvement reçu, non le jour du jour",
    ),
    // Story 35-5b (D5) : plus aucune entrée de code de production hors les deux permanentes.
    // Sortis de la liste, leur date venant de l'horloge de l'état ou de la `Lecture`, ou d'un
    // paramètre — `routes/audit_log.rs`, `bank_accounts.rs`, `exports.rs`,
    // `invoice_email.rs`, `invoices.rs` (sites 10 à 16), `services/postes_ouverts.rs`,
    // `rapports.rs` (sites 18 à 21) ; `kesh-db` `dunning_eligibility.rs` (site 22) et
    // `invoices.rs` (sites 23-25 ; son module de tests en date fixe, D9) ; `kesh-seed`
    // `lib.rs` (site 26) et `pieges.rs` (sites 27-28).
    // Story 35-5c (D1, D2) : sortis de la liste — le module de tests de `kesh-db`
    // `journal_entries.rs` (50 : `setup()` lit le jour suisse une fois, ses tests et
    // `lettrer_dans` le réemploient) ; `kesh-api` `accounts_e2e.rs` (2),
    // `admin_full_import_e2e.rs` (3), `credit_card_e2e.rs` (3), `invoice_delete_e2e.rs` (2),
    // `invoice_unvalidate_e2e.rs` (6), `mcp_enveloppe_e2e.rs` (1),
    // `reconciliation_link_e2e.rs` (1), leurs montages lisant le jour de l'horloge de test.
    // Remédiation de la revue P3 de la 35-5a (exécution sous instant décalé) :
    // `journal_entry_reversal_e2e.rs` et `period_lock_e2e.rs` sortis de la liste.
    // Story 35-5b : sortis de la liste, leurs jours lisant l'horloge de test —
    // `bank_accounts_closed_e2e.rs` (`closedOn`), `dunning_reminders_e2e.rs`,
    // `fiscal_years_e2e.rs` (`seed_demo`), `homepage_summary_e2e.rs`, `mcp_outils_e2e.rs`,
    // `onboarding_audit_e2e.rs`, `onboarding_e2e.rs`, `open_items_e2e.rs`,
    // `services_motif.rs`, et `kesh-db` `dunning_eligibility.rs`.
    // --- Tests de `kesh-db`
    // Story 35-5a (AC9) : sortis de la liste, leurs jours lisant l'horloge de test —
    // `bank_account_opening_balance_e2e.rs`, `dates_bornes_e2e.rs`, `filet_bilan_clos_e2e.rs`,
    // `letterings_e2e.rs`, `opening_balances_e2e.rs`, `reconciliation_rules_e2e.rs`,
    // `rejeu_interblocage_e2e.rs`, `fiscal_years_repository.rs` ; `fiscal_years_e2e.rs` 2 → 1.
    // Remédiation de la revue P3 (D4) : `supplier_invoices_draft.rs` sorti de la liste,
    // son `aujourdhui()` lisant le jour de l'horloge de test.
    // Remédiation de la revue P2 (D4, inventaire parti du symptôme) : sortis de la liste,
    // leurs montages lisant le jour de l'horloge de test — `reconciliation_e2e.rs`,
    // `filet_bilan_clos.rs`, `invoice_settlement.rs`, `letterings.rs`, `open_items.rs`,
    // `reconciliation_cancel.rs`, `supplier_invoices_repository.rs`,
    // `support/lettering_documents.rs` (`jours_avant`), `kesh-report` `open_items_invariant.rs`.
];

fn ecarts(trouve: &BTreeMap<String, usize>, attendu: &[Exemption]) -> Vec<String> {
    let mut attendu_map = BTreeMap::new();
    for (f, n, _, _) in attendu {
        assert!(
            attendu_map.insert(f.to_string(), *n).is_none(),
            "{f} : deux entrées"
        );
    }
    let mut v = Vec::new();
    for (f, n) in trouve {
        let a = attendu_map.get(f).copied().unwrap_or(0);
        if a != *n {
            v.push(format!("{f} : {n} occurrence(s), {a} écrite(s)"));
        }
    }
    for (f, a) in &attendu_map {
        if !trouve.contains_key(f) {
            v.push(format!("{f} : 0 occurrence, {a} écrite(s)"));
        }
    }
    v
}

#[test]
fn inventaire_des_dates_du_jour() {
    let e = ecarts(&inventaire(&sources()), EXEMPTIONS);
    assert!(
        e.is_empty(),
        "inventaire de la date du jour (liste close, égalité stricte) :\n{}",
        e.join("\n")
    );
}

// ---------------------------------------------------------------------------
// 2. Le durcissement de la plomberie de test
// ---------------------------------------------------------------------------

/// Où une garde de durcissement balaie.
#[derive(Clone, Copy)]
enum Portee {
    /// `crates/*/src` et `crates/*/tests`.
    SrcEtTests,
    /// `crates/*/src` seulement.
    Src,
}

fn dans(portee: Portee, f: &str) -> bool {
    match portee {
        Portee::SrcEtTests => true,
        Portee::Src => f.split('/').nth(1) == Some("src"),
    }
}

/// Une garde de durcissement : un motif compté, `use` compris, sur le texte sans commentaires.
struct Durcissement {
    nom: &'static str,
    motif: &'static str,
    portee: Portee,
    /// Retirer les instructions `use` avant de compter (le seul compte de `HorlogeSysteme`).
    sans_use: bool,
    /// Lignes qui ne comptent pas (définition et en-tête d'`impl`), après retrait des `use`.
    lignes_ecartees: &'static [&'static str],
    attendu: &'static [(&'static str, usize)],
}

/// Retire les instructions `use`, `pub use`, `pub(…) use` : de leur début de ligne au premier `;`.
fn sans_instructions_use(texte: &str) -> String {
    let debut = re(r"^\s*(pub(\s*\([^)]*\))?\s+)?use\s");
    let mut v = Vec::new();
    let mut dans_use = false;
    for l in texte.lines() {
        if !dans_use && debut.is_match(l) {
            dans_use = true;
        }
        if dans_use {
            if l.contains(';') {
                dans_use = false;
            }
            continue;
        }
        v.push(l);
    }
    v.join("\n")
}

fn compte_durcissement(d: &Durcissement, texte: &str) -> usize {
    let mut t = sans_commentaires(texte);
    if d.sans_use {
        t = sans_instructions_use(&t);
    }
    let ecartees: Vec<Regex> = d.lignes_ecartees.iter().map(|m| re(m)).collect();
    let motif = re(d.motif);
    t.lines()
        .filter(|l| !ecartees.iter().any(|e| e.is_match(l)))
        .map(|l| motif.find_iter(l).count())
        .sum()
}

fn ecarts_durcissement(d: &Durcissement, sources: &[(String, String)]) -> Vec<String> {
    let trouve: BTreeMap<String, usize> = sources
        .iter()
        .filter(|(f, _)| dans(d.portee, f))
        .map(|(f, t)| (f.clone(), compte_durcissement(d, t)))
        .filter(|(_, n)| *n > 0)
        .collect();
    let attendu: Vec<Exemption> = d.attendu.iter().map(|(f, n)| (*f, *n, "", "")).collect();
    ecarts(&trouve, &attendu)
        .into_iter()
        .map(|e| format!("[{}] {e}", d.nom))
        .collect()
}

const DURCISSEMENTS: &[Durcissement] = &[
    Durcissement {
        nom: "littéral KESH_TEST_INSTANT",
        motif: r#""KESH_TEST_INSTANT""#,
        portee: Portee::SrcEtTests,
        sans_use: false,
        lignes_ecartees: &[],
        // La constante, et l'attribut `should_panic` de son test (qui exige un littéral).
        attendu: &[("kesh-core/src/horloge.rs", 2)],
    },
    Durcissement {
        nom: "NOM_VARIABLE_INSTANT",
        motif: r"\bNOM_VARIABLE_INSTANT\b",
        portee: Portee::SrcEtTests,
        sans_use: false,
        lignes_ecartees: &[],
        // 0 ailleurs, `main.rs` et `lib.rs` compris. `configuration_transmise.rs` : la
        // lecture admise de `horloge_de_test` (forme exacte) et la liste des variables de
        // tests, lue sur la constante (C-e355a0-7).
        attendu: &[
            ("kesh-core/src/horloge.rs", 3),
            ("kesh-api/src/horloge.rs", 2),
            ("kesh-api/tests/configuration_transmise.rs", 2),
            ("kesh-db/tests/support/jour.rs", 2),
            ("kesh-report/tests/support/jour.rs", 2),
        ],
    },
    Durcissement {
        nom: "instant_de_test",
        motif: r"\binstant_de_test\b",
        portee: Portee::SrcEtTests,
        sans_use: false,
        lignes_ecartees: &[],
        // `kesh-core` : 6 → 9 à la remédiation P1 (E2, E5 : blanc, décalage).
        attendu: &[
            ("kesh-core/src/horloge.rs", 9),
            ("kesh-api/src/horloge.rs", 2),
            ("kesh-db/tests/support/jour.rs", 2),
            ("kesh-report/tests/support/jour.rs", 2),
        ],
    },
    Durcissement {
        nom: "horloge_depuis",
        motif: r"\bhorloge_depuis\b",
        portee: Portee::Src,
        sans_use: false,
        lignes_ecartees: &[],
        // Définition, appel par `horloge_de_test`, deux tests du module.
        attendu: &[("kesh-api/src/horloge.rs", 4)],
    },
    Durcissement {
        nom: "new_for_tests",
        motif: r"\bnew_for_tests\b",
        portee: Portee::Src,
        sans_use: false,
        lignes_ecartees: &[],
        // Sa définition seule : aucun appel de production, ni de `mod tests` de `src`.
        attendu: &[("kesh-api/src/lib.rs", 1)],
    },
    Durcissement {
        nom: "horloge_de_test",
        motif: r"\bhorloge_de_test\b",
        portee: Portee::Src,
        sans_use: false,
        lignes_ecartees: &[],
        // Sa définition ; son appel par `new_for_tests`.
        attendu: &[("kesh-api/src/horloge.rs", 1), ("kesh-api/src/lib.rs", 1)],
    },
    Durcissement {
        nom: "HorlogeSysteme construit",
        motif: r"\bHorlogeSysteme\b",
        portee: Portee::SrcEtTests,
        sans_use: true,
        lignes_ecartees: &[
            r"^\s*pub\s+struct\s+HorlogeSysteme\b",
            r"^\s*impl\b.*\bfor\s+HorlogeSysteme\b",
        ],
        // L'horloge de production (`main.rs`) ; la branche réelle de `horloge_depuis`.
        attendu: &[("kesh-api/src/main.rs", 1), ("kesh-api/src/horloge.rs", 1)],
    },
    Durcissement {
        nom: "HorlogeFixe",
        motif: r"\bHorlogeFixe\b",
        portee: Portee::Src,
        sans_use: false,
        lignes_ecartees: &[],
        // Définition et tests ; import et branche fixe de `horloge_depuis` ; `test_state()`
        // d'un `mod tests`. 0 dans `main.rs`, `lib.rs` et tout autre fichier de `src` :
        // une `HorlogeFixe(Utc::now())` de production figerait le jour au démarrage.
        // `kesh-core` : 5 → 6 à la remédiation P1 (E5).
        attendu: &[
            ("kesh-core/src/horloge.rs", 6),
            ("kesh-api/src/horloge.rs", 2),
            ("kesh-api/src/middleware/auth.rs", 1),
        ],
    },
];

/// Les fichiers des helpers de jour, où aucune mémoire n'est admise.
const SANS_MEMOIRE: &[&str] = &[
    "kesh-core/src/horloge.rs",
    "kesh-api/src/horloge.rs",
    "kesh-api/tests/common/jour.rs",
    "kesh-db/tests/support/jour.rs",
    "kesh-report/tests/support/jour.rs",
];

const MEMOIRES: &str = r"\bstatic\b|\bOnceLock\b|\bLazyLock\b|\blazy_static!|\bthread_local!";

fn ecarts_memoire(sources: &[(String, String)]) -> Vec<String> {
    let motif = re(MEMOIRES);
    let mut v = Vec::new();
    for f in SANS_MEMOIRE {
        match sources.iter().find(|(g, _)| g == f) {
            None => v.push(format!("[mémoire] {f} introuvable")),
            Some((_, t)) => {
                let n = motif.find_iter(&sans_commentaires(t)).count();
                if n > 0 {
                    v.push(format!("[mémoire] {f} : {n} mémoire(s)"));
                }
            }
        }
    }
    v
}

// ---------------------------------------------------------------------------
// 3. L'horloge réelle d'un test
// ---------------------------------------------------------------------------

/// L'heure réelle (`Utc::now()`, chemin qualifié ou non) passée **directement** à `jour_suisse`
/// ou à `HorlogeFixe`. Appliqué au texte entier sans ses lignes `//` : `\s` couvre les retours à
/// la ligne, une forme coupée est vue. Portée : `crates/*/src` (production et `mod tests`) et
/// `crates/*/tests` — en production, la forme contournerait aussi l'horloge de l'état.
const HORLOGE_REELLE: &str = r"\b(jour_suisse|HorlogeFixe)\s*\(\s*(::\s*)?([A-Za-z_][A-Za-z0-9_]*\s*::\s*)*Utc\s*::\s*now\s*\(";

/// La liste close des lectures admises, chacune justifiée par la ligne lue (revue P1 de la
/// 35-5c, B2/E6 ; C-e355c-8).
const HORLOGE_REELLE_ADMISES: &[Exemption] = &[
    (
        "kesh-db/src/repositories/journal_entries.rs",
        1,
        "35-5c (D1, C-e355c-1)",
        "`setup()` du `mod tests` : `let today = kesh_core::horloge::jour_suisse(chrono::Utc::now());` \
         — le binaire `lib` de `kesh-db` n'a pas d'horloge de test ; le jour est lu une fois et \
         réemployé par ses 51 appels (`setup(&pool)` dans le `mod tests`, définition et deux \
         doc-comments exclus ; recompté à la clôture de la 35-5c, C5)",
    ),
    (
        "kesh-api/src/middleware/auth.rs",
        1,
        "35-5a0",
        "`test_state()` du `mod tests` : `horloge: …HorlogeFixe(chrono::Utc::now())` — les tests \
         du middleware d'authentification ne datent rien au jour ; un `mod tests` de `src` ne lit \
         pas la variable d'instant (commentaire de la ligne précédente)",
    ),
];

fn ecarts_horloge_reelle(sources: &[(String, String)]) -> Vec<String> {
    let motif = re(HORLOGE_REELLE);
    let trouve: BTreeMap<String, usize> = sources
        .iter()
        .map(|(f, t)| (f.clone(), motif.find_iter(&sans_commentaires(t)).count()))
        .filter(|(_, n)| *n > 0)
        .collect();
    ecarts(&trouve, HORLOGE_REELLE_ADMISES)
        .into_iter()
        .map(|e| format!("[horloge réelle d'un test] {e}"))
        .collect()
}

#[test]
fn horloge_reelle_d_un_test() {
    let e = ecarts_horloge_reelle(&sources());
    assert!(
        e.is_empty(),
        "horloge réelle passée à jour_suisse / HorlogeFixe (liste close, égalité stricte) — \
         un test de `kesh-api` prend `common::jour::aujourd_hui_test()` :\n{}",
        e.join("\n")
    );
}

// ---------------------------------------------------------------------------
// 4. Le jour d'un instant enregistré (Story 36-10, #1053, D5)
// ---------------------------------------------------------------------------

/// Le jour civil tiré d'un **instant enregistré** : en SQL, `DATE(` (casse respectée — le SQL du
/// dépôt s'écrit en capitales, et `date(` minuscule est un helper de test courant) ; en Rust,
/// `.date()` sur un `NaiveDateTime`. Un instant UTC coupé à son jour UTC est le symptôme de #1053
/// (`DATE(rmd.last_sent_at)`, l'ancre de la réconciliation) : le jour de Zurich d'un instant se
/// prend par `jour_suisse`. Motifs sans lookahead (la crate `regex` n'en a pas) : `DATE_FORMAT(`,
/// `STR_TO_DATE(`, `CAST(… AS DATE)`, `CURRENT_DATE` ne correspondent pas (bornés par `\b` et
/// suivis de `(`). Appliqués au texte de l'inventaire (lignes `//` écartées, blancs réduits autour
/// des `.`), sur `crates/*/src` seulement.
///
/// **Angles morts assumés** : `date(` en minuscules ; un jour tiré par `CAST(x AS DATE)` (seuls
/// les `CAST(GREATEST(…) AS DATE)` de `reconciliation.rs`, sur des `DATE`, existent au
/// 2026-11-15) ou par `format("%Y-%m-%d")` d'un instant ; un instant porté par une variable que
/// rien ne nomme ; **les bornes d'un jour posées par `and_hms*`** — la classe de #1147, que seul le
/// test `bornes_du_filtre_jours_de_zurich_et_plafond` (`kesh-db`, `repositories/audit_log.rs`)
/// tient ; et **le SQL hors `.rs`**, exécuté à l'import d'une sauvegarde : les `.sql` de
/// `crates/kesh-db/src/post_restore/` et les deux migrations que `post_restore.rs` inclut depuis
/// `../migrations/` (aucun `DATE(` au 2026-11-15).
const JOUR_D_UN_INSTANT: &[&str] = &[r"\bDATE\s*\(", r"\.date\s*\(\s*\)"];

/// La liste close, comptée depuis l'exécution (Story 36-10) : trois `.date()`, aucun `DATE(`.
const JOUR_D_UN_INSTANT_ADMIS: &[Exemption] = &[
    (
        "kesh-api/src/routes/dunning_reminders.rs",
        1,
        "36-10 (D5)",
        "`borner(body.sent_at.date(), \"sentAt\")?;` — contrôle de la plage stockable de \
         l'**instant** (Story 33-4) : c'est son jour UTC, celui de la colonne, qui compte. Le futur \
         est refusé avant (`record_manual_reminder`, garde du futur) ; jour UTC et jour suisse ne divergent d'année que la nuit du \
         31 décembre 999, où le jour UTC refuse (à juste titre : l'instant précède \
         `1000-01-01 00:00` UTC) ce que le jour suisse admettrait (revue P1 de la 36-10, B1-4, E1-2)",
    ),
    (
        "kesh-api/src/routes/invoices.rs",
        1,
        "36-10 (D5)",
        "`.map(|d| format_date(&d.date()))` — `paid_at` du CSV de l'échéancier, une date posée à \
         minuit (C-e355b-6), non un instant",
    ),
    (
        "kesh-api/src/routes/payment_batches.rs",
        1,
        "36-10 (D5)",
        "`requested_execution_date: moment.date(),` — fixture du `mod tests` du fichier",
    ),
];

fn occurrences_jour_d_un_instant(texte: &str) -> usize {
    let t = texte_inventaire(texte);
    JOUR_D_UN_INSTANT
        .iter()
        .map(|f| re(f).find_iter(&t).count())
        .sum()
}

fn ecarts_jour_d_un_instant(sources: &[(String, String)]) -> Vec<String> {
    let trouve: BTreeMap<String, usize> = sources
        .iter()
        .filter(|(f, _)| dans(Portee::Src, f))
        .map(|(f, t)| (f.clone(), occurrences_jour_d_un_instant(t)))
        .filter(|(_, n)| *n > 0)
        .collect();
    ecarts(&trouve, JOUR_D_UN_INSTANT_ADMIS)
        .into_iter()
        .map(|e| format!("[jour d'un instant enregistré] {e}"))
        .collect()
}

#[test]
fn jour_d_un_instant_enregistre() {
    let e = ecarts_jour_d_un_instant(&sources());
    assert!(
        e.is_empty(),
        "jour civil tiré d'un instant enregistré (liste close, égalité stricte) — le jour de \
         Zurich d'un instant se prend par `kesh_core::horloge::jour_suisse` :\n{}",
        e.join("\n")
    );
}

// ---------------------------------------------------------------------------
// 5. La date du jour se lit avant le rejeu (Story 94-5, #1105, D6)
// ---------------------------------------------------------------------------

/// Les quatre enveloppes de rejeu sur interblocage : `retry_on_deadlock`,
/// `retry_on_deadlock_with` et `retry_app_on_deadlock` (`kesh-db::retry`, `kesh-api::retry`),
/// et la quatrième, publique, `retry_with` (`kesh-api/src/routes/reconciliation.rs`,
/// `kesh-seed/src/lib.rs`).
const ENVELOPPES_DE_REJEU: &[&str] = &[
    "retry_on_deadlock",
    "retry_on_deadlock_with",
    "retry_app_on_deadlock",
    "retry_with",
];

/// Ce qui lit l'horloge du jour, cherché dans l'étendue d'un appel de rejeu : sur le masque
/// (chaînes et commentaires blanchis) `.aujourd_hui(`, `horloge`, `Utc::now`, `jour_suisse(` ;
/// dans les littéraux de l'étendue `CURDATE` (SQL).
const LECTURES_D_HORLOGE: &[&str] = &[".aujourd_hui(", "horloge", "Utc::now", "jour_suisse("];

/// **Anti-muet : un plancher, non une égalité.** Le nombre d'appels de rejeu vus dans
/// `crates/*/src`, **hors blocs de test** et hors définitions, ne descend pas sous ce plancher :
/// une route neuve d'un autre epic ne rougit pas la garde, un balayage qui ne voit plus rien si.
/// Mesuré le 2026-12-08 : 77 appels vus hors tests ; le plancher se pose un peu en dessous.
const PLANCHER_APPELS_DE_REJEU: usize = 70;

/// La variable `aujourd_hui` lue **avant** le rejeu et passée à la fermeture est le cas voulu
/// (`reverse_journal_entry` de `routes/journal_entries.rs`, `reconciliation.rs`, juste avant `retry_with`).
///
/// **Angles morts assumés** (cas rares, sans effet sur les comptes : décision du 2026-12-04) :
/// - une lecture d'horloge dans une fonction **appelée** par la fermeture (garde lexicale, sans
///   analyse d'appel) ;
/// - une fermeture **liée avant** l'appel (`let op = || async { … horloge … };
///   retry_on_deadlock("x", op)`) : hors de l'étendue lue (aucun cas réel : les appels sans
///   fermeture littérale sont les enveloppes de `retry.rs`) ;
/// - un appel par alias (`use … as …`) ou avec turbofish (`retry_on_deadlock::<…>(`) ;
/// - un `'\''` dans la fermeture, que `lexique::decouper` lit mal (il cherche la quote fermante
///   depuis `i + 2` : défaut revenant à la story de #727) ;
/// - `maintenant_ms(` (`kesh-api/src/routes/exchange_rates.rs`, dans la fermeture de
///   `acknowledge_notices` ; `recuperation.rs` y lit `Utc::now`) : c'est un **instant
///   d'acquittement**, non un jour ; la garde vise la date du jour.
///
/// Rend `(appels vus hors tests, fautes)` pour une source.
fn rejeux_et_horloge(fichier: &str, source: &str) -> (usize, Vec<String>) {
    let (litteraux, masque) = lexique::decouper(source);
    let tests = lexique::blocs_de_test(&masque);
    let b = masque.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut vus = 0;
    let mut fautes = Vec::new();
    for nom in ENVELOPPES_DE_REJEU {
        let appel = format!("{nom}(");
        let mut depuis = 0;
        while let Some(n) = masque[depuis..].find(&appel) {
            let p = depuis + n;
            depuis = p + appel.len();
            if p > 0 && ident(b[p - 1]) {
                continue; // `xretry_with(` : un autre nom
            }
            if masque[..p].trim_end().ends_with("fn")
                || tests.iter().any(|(de, a)| p >= *de && p <= *a)
            {
                continue; // définition, ou bloc de test
            }
            vus += 1;
            // Parenthèses appariées sur le masque : l'étendue de l'appel.
            let ouvrante = p + nom.len();
            let mut prof = 0usize;
            let mut fin = masque.len();
            for (k, c) in masque[ouvrante..].char_indices() {
                match c {
                    '(' => prof += 1,
                    ')' => {
                        prof -= 1;
                        if prof == 0 {
                            fin = ouvrante + k;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let ligne = source[..p].matches('\n').count() + 1;
            let etendue = &masque[ouvrante..fin];
            for lecture in LECTURES_D_HORLOGE {
                if etendue.contains(lecture) {
                    fautes.push(format!(
                        "[date du jour avant le rejeu] {fichier}:{ligne} : `{nom}(` lit l'horloge \
                         (`{lecture}`) dans sa fermeture : la date du jour se lit AVANT le rejeu"
                    ));
                }
            }
            if litteraux.iter().any(|l| {
                l.debut > ouvrante && l.debut < fin && l.texte.to_uppercase().contains("CURDATE")
            }) {
                fautes.push(format!(
                    "[date du jour avant le rejeu] {fichier}:{ligne} : `{nom}(` écrit `CURDATE` \
                     dans sa fermeture"
                ));
            }
        }
    }
    (vus, fautes)
}

/// Les sources de production `crates/*/src` : (chemin relatif à `crates/`, texte).
fn sources_de_production() -> Vec<(String, String)> {
    let racine = racine();
    let mut chemins = Vec::new();
    for c in std::fs::read_dir(&racine).unwrap() {
        let c = c.unwrap().path();
        if c.is_dir() && c.join("src").is_dir() {
            fichiers_rs(&c.join("src"), &mut chemins);
        }
    }
    chemins.sort();
    chemins
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&racine)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, std::fs::read_to_string(&p).unwrap())
        })
        .collect()
}

/// Les appels de rejeu vus et les fautes sur l'ensemble de `crates/*/src`.
fn rejeux_et_horloge_reels() -> (usize, Vec<String>) {
    let mut vus = 0;
    let mut fautes = Vec::new();
    for (fichier, source) in sources_de_production() {
        let (n, f) = rejeux_et_horloge(&fichier, &source);
        vus += n;
        fautes.extend(f);
    }
    (vus, fautes)
}

#[test]
fn la_date_du_jour_se_lit_avant_le_rejeu() {
    let (vus, fautes) = rejeux_et_horloge_reels();
    assert!(
        vus >= PLANCHER_APPELS_DE_REJEU,
        "anti-muet : {vus} appels de rejeu vus, plancher {PLANCHER_APPELS_DE_REJEU} — le balayage \
         ne voit plus les appels ?"
    );
    assert!(
        fautes.is_empty(),
        "la date du jour se lit AVANT le rejeu (une fermeture rejouée relirait le jour) :\n{}",
        fautes.join("\n")
    );
}

/// Sondes de la famille 5 : ce que la garde annonce rougit ; le cas voulu passe.
#[test]
fn sonde_la_date_du_jour_dans_un_rejeu_rougit() {
    let f = "kesh-api/src/routes/x.rs";
    // Le cas voulu : la date lue AVANT le rejeu et passée à la fermeture, comme
    // `reconciliation.rs` juste avant `retry_with(`.
    let voulu = "async fn h(state: &S) {\n    let aujourd_hui = state.horloge.aujourd_hui();\n    \
                 let r = retry_with(\"x\", N, |e: &E| crate::retry::is_app_deadlock(e), || async {\n        \
                 faire(aujourd_hui).await\n    }).await;\n}\n";
    let (vus, fautes) = rejeux_et_horloge(f, voulu);
    assert_eq!((vus, fautes.len()), (1, 0), "{fautes:?}");
    // La même forme, l'horloge lue DANS la fermeture : rouge.
    let faux = "async fn h(state: &S) {\n    let r = retry_with(\"x\", N, |e: &E| false, || async {\n        \
                let j = state.horloge.aujourd_hui();\n        faire(j).await\n    }).await;\n}\n";
    let (vus, fautes) = rejeux_et_horloge(f, faux);
    assert_eq!(vus, 1);
    assert!(
        fautes.iter().any(|m| m.contains("`.aujourd_hui(`")),
        "{fautes:?}"
    );
    // Les trois autres enveloppes.
    for enveloppe in [
        "retry_on_deadlock",
        "retry_on_deadlock_with",
        "retry_app_on_deadlock",
    ] {
        let src = format!("fn h() {{ {enveloppe}(|| async {{ let j = jour_suisse(x); }}) }}\n");
        let (_, fautes) = rejeux_et_horloge(f, &src);
        assert!(!fautes.is_empty(), "{enveloppe}");
    }
    // Un appel coupé sur plusieurs lignes ; `Utc::now` ; `CURDATE` dans un littéral SQL.
    let coupe = "fn h() { retry_on_deadlock(\n    || async {\n        let t = chrono::Utc::now();\n    },\n) }\n";
    assert!(!rejeux_et_horloge(f, coupe).1.is_empty());
    let sql = "fn h() { retry_on_deadlock(|| async { sqlx::query(\"SELECT CURDATE()\") }) }\n";
    assert!(!rejeux_et_horloge(f, sql).1.is_empty());
    // Ni une définition, ni un bloc de test, ni un commentaire, ni un autre nom ne comptent.
    let neutre = "pub async fn retry_with(x: X) {}\n// retry_with(|| horloge)\nfn k() { xretry_with(|| horloge); }\n\
                  #[cfg(test)]\nmod tests { fn t() { retry_with(|| horloge); } }\n";
    assert_eq!(rejeux_et_horloge(f, neutre), (0, vec![]));
}

fn tous_les_ecarts(sources: &[(String, String)]) -> Vec<String> {
    let mut v = ecarts(&inventaire(sources), EXEMPTIONS);
    for d in DURCISSEMENTS {
        v.extend(ecarts_durcissement(d, sources));
    }
    v.extend(ecarts_memoire(sources));
    v.extend(ecarts_horloge_reelle(sources));
    v.extend(ecarts_jour_d_un_instant(sources));
    v
}

#[test]
fn durcissement_de_la_plomberie_de_test() {
    let s = sources();
    let mut e = Vec::new();
    for d in DURCISSEMENTS {
        e.extend(ecarts_durcissement(d, &s));
    }
    e.extend(ecarts_memoire(&s));
    assert!(e.is_empty(), "durcissement :\n{}", e.join("\n"));
}

// ---------------------------------------------------------------------------
// Sondes (AC5) — sur les sources réelles, un fichier modifié à la fois
// ---------------------------------------------------------------------------

/// Les sources réelles, `ajout` ajouté en fin du fichier `f` (créé s'il manque).
fn avec(f: &str, ajout: &str) -> Vec<(String, String)> {
    let mut s = sources();
    match s.iter_mut().find(|(g, _)| g == f) {
        Some((_, t)) => {
            t.push('\n');
            t.push_str(ajout);
            t.push('\n');
        }
        None => s.push((f.to_string(), ajout.to_string())),
    }
    s
}

/// La sonde rougit, et par la garde attendue (`marque` : un fragment de son message).
fn rouge(f: &str, ajout: &str, marque: &str) {
    let e = tous_les_ecarts(&avec(f, ajout));
    assert!(
        e.iter().any(|l| l.contains(marque) && l.contains(f)),
        "sonde muette — {f} + {ajout:?} devait rougir par « {marque} » : {e:?}"
    );
}

fn vert(f: &str, ajout: &str) {
    let e = tous_les_ecarts(&avec(f, ajout));
    assert!(e.is_empty(), "sonde rouge — {f} + {ajout:?} : {e:?}");
}

#[test]
fn sonde_les_sources_reelles_sont_vertes_et_ce_fichier_seul_est_exclu() {
    let s = sources();
    assert!(tous_les_ecarts(&s).is_empty());
    assert!(s.iter().all(|(f, _)| f != CE_FICHIER));
    assert!(
        s.iter().any(|(f, _)| f == "kesh-api/tests/horloge_etat.rs"),
        "un autre fichier du même dossier est lu"
    );
}

#[test]
fn sonde_une_forme_ajoutee_rougit_entiere_ou_coupee() {
    rouge(
        "kesh-api/src/lib.rs",
        "fn f() { let _ = chrono::Utc::now().date_naive(); }",
        "kesh-api/src/lib.rs : 1",
    );
    rouge(
        "kesh-api/src/lib.rs",
        "fn f() {\n    let _ = chrono::Utc::now()\n        .date_naive();\n}",
        "kesh-api/src/lib.rs : 1",
    );
    rouge(
        "kesh-api/tests/horloge_etat.rs",
        "const Q: &str = \"SELECT CURDATE()\";",
        "horloge_etat.rs : 1",
    );
    // Un compte + 1 dans un fichier déjà exempté rougit aussi (Story 35-5c : l'entrée de
    // `journal_entries.rs` sortie de la liste, la sonde vise une entrée permanente).
    rouge(
        "kesh-api/src/routes/admin.rs",
        "fn f() { let _ = chrono::Utc::now().date_naive(); }",
        "2 occurrence(s), 1 écrite(s)",
    );
    // Story 35-5c (AC4) — dans un test : un module de tests de `src` sorti de la liste, un
    // fichier de `tests` sorti de la liste, entière ou coupée sur deux lignes.
    rouge(
        "kesh-db/src/repositories/journal_entries.rs",
        "fn f() { let _ = chrono::Utc::now().date_naive(); }",
        "journal_entries.rs : 1 occurrence(s), 0 écrite(s)",
    );
    rouge(
        "kesh-api/tests/accounts_e2e.rs",
        "fn f() { let _ = Utc::now().date_naive(); }",
        "accounts_e2e.rs : 1 occurrence(s), 0 écrite(s)",
    );
    rouge(
        "kesh-api/tests/invoice_unvalidate_e2e.rs",
        "fn f() {\n    let _ = chrono::Utc::now()\n        .naive_utc()\n        .date();\n}",
        "invoice_unvalidate_e2e.rs : 1 occurrence(s), 0 écrite(s)",
    );
    // Une ligne `//` est écartée.
    vert("kesh-api/src/lib.rs", "// chrono::Utc::now().date_naive()");
}

#[test]
fn sonde_une_exemption_portee_a_plus_un_rougit() {
    let mut liste: Vec<Exemption> = EXEMPTIONS.to_vec();
    let i = liste
        .iter()
        .position(|(f, ..)| *f == "kesh-core/src/horloge.rs")
        .unwrap();
    liste[i].1 += 1;
    let e = ecarts(&inventaire(&sources()), &liste);
    assert_eq!(
        e,
        vec!["kesh-core/src/horloge.rs : 1 occurrence(s), 2 écrite(s)".to_string()]
    );
}

#[test]
fn sonde_les_gardes_de_durcissement_rougissent() {
    rouge(
        "kesh-api/src/lib.rs",
        "const V: &str = \"KESH_TEST_INSTANT\";",
        "[littéral KESH_TEST_INSTANT]",
    );
    rouge(
        "kesh-api/src/routes/admin.rs",
        "fn f() -> kesh_api::horloge::HorlogeSysteme { kesh_api::horloge::HorlogeSysteme }",
        "[HorlogeSysteme construit]",
    );
    rouge(
        "kesh-db/tests/support/jour.rs",
        "static H: std::sync::OnceLock<u8> = std::sync::OnceLock::new();",
        "[mémoire]",
    );
    rouge(
        "kesh-api/src/routes/admin.rs",
        "fn f(p: P, c: C, r: R, i: I) { let _ = crate::AppState::new_for_tests(p, c, r, i); }",
        "[new_for_tests]",
    );
    rouge(
        "kesh-api/src/routes/admin.rs",
        "fn f() { let _ = crate::AppState::new_for_tests; }",
        "[new_for_tests]",
    );
}

#[test]
fn sonde_l_horloge_reelle_d_un_test_rougit() {
    let m = "[horloge réelle d'un test]";
    // Dans un fichier de `tests`, qualifiée, puis coupée sur plusieurs lignes.
    rouge(
        "kesh-api/tests/accounts_e2e.rs",
        "fn f() { let _ = kesh_core::horloge::jour_suisse(chrono::Utc::now()); }",
        m,
    );
    rouge(
        "kesh-api/tests/horloge_etat.rs",
        "fn f() {\n    let _ = jour_suisse(\n        Utc::now(),\n    );\n}",
        m,
    );
    // `HorlogeFixe(Utc::now())` dans `tests/`, que la garde `HorlogeFixe` (portée `src`) ignore.
    rouge(
        "kesh-api/tests/credit_card_e2e.rs",
        "fn f() { let _ = HorlogeFixe(chrono::Utc::now()); }",
        m,
    );
    // Une seconde lecture dans le module admis rougit (le compte, non le fichier, est clos).
    rouge(
        "kesh-db/src/repositories/journal_entries.rs",
        "fn f() { let _ = kesh_core::horloge::jour_suisse(chrono::Utc::now()); }",
        "journal_entries.rs : 2 occurrence(s), 1 écrite(s)",
    );
    // Un instant donné, un `Utc::now()` qui ne va pas au jour, un commentaire : vert.
    vert(
        "kesh-api/tests/horloge_etat.rs",
        "fn f(i: chrono::DateTime<chrono::Utc>) { let _ = jour_suisse(i); let _ = chrono::Utc::now().timestamp(); }",
    );
    vert(
        "kesh-api/tests/horloge_etat.rs",
        "// jour_suisse(chrono::Utc::now())",
    );
}

#[test]
fn sonde_le_jour_d_un_instant_enregistre_rougit() {
    let m = "[jour d'un instant enregistré]";
    // Le motif SQL se compile avec `regex` et compte le site de #1053.
    assert_eq!(
        occurrences_jour_d_un_instant(
            "const Q: &str = \"COALESCE(DATE(rmd.last_sent_at), i.date)\";"
        ),
        1
    );
    // Les formes voisines ne comptent pas.
    assert_eq!(
        occurrences_jour_d_un_instant(
            "const Q: &str = \"DATE_FORMAT(x, '%Y') STR_TO_DATE(y) CAST(z AS DATE) CURRENT_DATE\";"
        ),
        0
    );
    // Dans un fichier propre de `src`, entière puis coupée sur deux lignes.
    rouge(
        "kesh-db/src/repositories/audit_log.rs",
        "const Q: &str = \"SELECT DATE(created_at) FROM audit_log\";",
        &format!("{m} kesh-db/src/repositories/audit_log.rs : 1 occurrence(s), 0 écrite(s)"),
    );
    rouge(
        "kesh-db/src/repositories/audit_log.rs",
        "const Q: &str = \"SELECT COALESCE(DATE\n    (created_at), x) FROM audit_log\";",
        m,
    );
    rouge(
        "kesh-db/src/repositories/invoices.rs",
        "fn f(n: chrono::NaiveDateTime) -> chrono::NaiveDate {\n    n\n        .date()\n}",
        &format!("{m} kesh-db/src/repositories/invoices.rs : 1 occurrence(s), 0 écrite(s)"),
    );
    // Un compte + 1 dans un fichier admis rougit.
    rouge(
        "kesh-api/src/routes/dunning_reminders.rs",
        "fn f(n: chrono::NaiveDateTime) -> chrono::NaiveDate { n.date() }",
        &format!("{m} kesh-api/src/routes/dunning_reminders.rs : 2 occurrence(s), 1 écrite(s)"),
    );
    // Hors de `src` (un fichier de `tests`) et dans un commentaire : vert.
    vert(
        "kesh-api/tests/horloge_etat.rs",
        "fn f(n: chrono::NaiveDateTime) -> chrono::NaiveDate { n.date() }",
    );
    vert(
        "kesh-db/src/repositories/audit_log.rs",
        "// SELECT DATE(created_at) FROM audit_log",
    );
}

#[test]
fn sonde_main_rs_ne_peut_ni_lire_la_variable_ni_fixer_l_horloge() {
    let m = "kesh-api/src/main.rs";
    rouge(
        m,
        "fn f() { let _ = std::env::var(NOM_VARIABLE_INSTANT); }",
        "[NOM_VARIABLE_INSTANT]",
    );
    rouge(
        m,
        "fn f() { let _ = instant_de_test(None); }",
        "[instant_de_test]",
    );
    rouge(
        m,
        "fn f() { let _ = horloge_depuis(None); }",
        "[horloge_depuis]",
    );
    rouge(
        m,
        "fn f() { let _ = HorlogeFixe(chrono::Utc::now()); }",
        "[HorlogeFixe]",
    );
    // L'import compte, même renommé.
    rouge(
        m,
        "use kesh_api::horloge::horloge_de_test as h;",
        "[horloge_de_test]",
    );
    // Un commentaire ne compte pas.
    vert(m, "// NOM_VARIABLE_INSTANT");
    // Un import groupé de `HorlogeSysteme` n'est pas une construction.
    vert(m, "use kesh_api::{\n    horloge::HorlogeSysteme,\n};");
}
