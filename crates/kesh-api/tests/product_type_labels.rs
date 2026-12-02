//! Story 70-1a (#1832, AC-11, F7) — **chaque type d'article a son libellé dans
//! les quatre locales**.
//!
//! La liste des types est tenue dans le code (`kesh_core::products::ProductType`),
//! sans migration pour un type neuf : rien d'autre ne rappellerait qu'un type
//! ajouté demande aussi ses quatre libellés `product-type-<code>`. Ce test le
//! rappelle (mutation M8 : un code ajouté à `ProductType::ALL` sans libellé le
//! fait rougir).

use std::path::Path;

use kesh_core::products::ProductType;
use kesh_i18n::{I18nBundle, Locale};

#[test]
fn chaque_type_a_son_libelle_dans_chaque_locale() {
    let bundle = I18nBundle::load(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("kesh-i18n/locales")
            .as_path(),
    )
    .expect("catalogues");
    let mut manques = Vec::new();
    for locale in Locale::ALL {
        let messages = bundle.all_messages(&locale);
        for t in ProductType::ALL {
            let cle = format!("product-type-{}", t.code());
            match messages.get(&cle) {
                Some(v) if !v.trim().is_empty() => {}
                _ => manques.push(format!("{}:{cle}", locale.dir_name())),
            }
        }
    }
    assert!(
        manques.is_empty(),
        "libellés de type d'article manquants : {manques:?}"
    );
}
