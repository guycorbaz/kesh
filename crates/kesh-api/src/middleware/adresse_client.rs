//! L'adresse du client, aussi derrière un proxy (#173).
//!
//! [`AdresseClient`] est la seule lecture de l'adresse pour les limites d'essais,
//! leurs traces et l'audit. Sans proxy déclaré (`KESH_TRUSTED_PROXIES`), ou pour une
//! connexion qui n'en vient pas, c'est l'adresse de la connexion et l'en-tête ne se
//! lit pas. D'un proxy déclaré, Kesh lit `X-Forwarded-For` **de droite à gauche** et
//! s'arrête à la première adresse qui n'est pas un proxy déclaré : ce qui est plus à
//! gauche vient du client et ne se lit pas. `Forwarded` et `X-Real-IP` ne sont jamais
//! lus.
//!
//! ⚠️ **Pas la règle du serveur MCP** ([`crate::mcp::reseau::client`]) : son filtre
//! refuse le client dès qu'une entrée de la chaîne est illisible, où qu'elle soit. Ici,
//! un refus fermerait la connexion à un utilisateur légitime : une entrée illisible
//! arrête la lecture, et le dernier proxy atteint se compte.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use ipnet::IpNet;

use crate::AppState;

const EN_TETE: &str = "x-forwarded-for";

/// D'où vient une demande.
#[derive(Debug, Clone, Copy)]
pub struct AdresseClient {
    /// L'adresse entière, pour les traces et l'audit.
    pub adresse: IpAddr,
    /// Ce que comptent les limiteurs.
    pub cle: CleAdresse,
}

/// La clé d'un limiteur par adresse : l'IPv4, ou le réseau `/64` d'une IPv6, dont une
/// seule machine dispose en entier.
///
/// Ce module seul la construit, et elle n'a pas de `Display` : ni une adresse ne se
/// donne à un limiteur, ni une clé ne s'écrit à l'audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CleAdresse(IpAddr);

impl CleAdresse {
    /// La clé d'une adresse déjà normalisée (une IPv4 mappée ne se réduit pas).
    fn de(adresse: IpAddr) -> Self {
        Self(match adresse {
            IpAddr::V4(_) => adresse,
            IpAddr::V6(v6) => {
                let [a, b, c, d, ..] = v6.segments();
                IpAddr::V6(Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0))
            }
        })
    }
}

impl FromRequestParts<AppState> for AdresseClient {
    type Rejection = <ConnectInfo<SocketAddr> as FromRequestParts<AppState>>::Rejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        static AVERTISSEMENT: UneFois = UneFois::new();

        let ConnectInfo(connexion) =
            ConnectInfo::<SocketAddr>::from_request_parts(parts, state).await?;
        let pair = connexion.ip().to_canonical();
        let proxys = &state.config.trusted_proxies;
        if en_tete_d_un_inconnu(pair, &parts.headers, proxys) {
            AVERTISSEMENT.avertir(pair);
        }
        Ok(Self::lire(pair, &parts.headers, proxys))
    }
}

impl AdresseClient {
    fn lire(pair: IpAddr, en_tetes: &HeaderMap, proxys: &[IpNet]) -> Self {
        let adresse = client(pair, en_tetes, proxys);
        Self {
            adresse,
            cle: CleAdresse::de(adresse),
        }
    }
}

fn est_declare(proxys: &[IpNet], adresse: IpAddr) -> bool {
    proxys.iter().any(|r| r.contains(&adresse))
}

/// Le client d'une demande venue de `pair`. Quand la lecture finit sans client (en-tête
/// absent, entrée illisible, chaîne de proxys seulement), le dernier proxy atteint.
fn client(pair: IpAddr, en_tetes: &HeaderMap, proxys: &[IpNet]) -> IpAddr {
    let mut atteint = pair.to_canonical();
    if !est_declare(proxys, atteint) {
        return atteint;
    }
    // Plusieurs lignes valent une seule, réunie dans l'ordre. En octets : une entrée
    // illisible n'empêche pas de lire celles qui sont à sa droite.
    let de_droite_a_gauche = en_tetes
        .get_all(EN_TETE)
        .iter()
        .rev()
        .flat_map(|ligne| ligne.as_bytes().rsplit(|octet| *octet == b','));
    for entree in de_droite_a_gauche {
        let Some(adresse) = adresse_nue(entree) else {
            break;
        };
        atteint = adresse.to_canonical();
        if !est_declare(proxys, atteint) {
            break;
        }
    }
    atteint
}

fn adresse_nue(entree: &[u8]) -> Option<IpAddr> {
    std::str::from_utf8(entree.trim_ascii()).ok()?.parse().ok()
}

/// Vrai si la demande porte `X-Forwarded-For` sans venir d'un proxy déclaré : un
/// réglage oublié ou faux, ou un tiers qui l'écrit lui-même.
fn en_tete_d_un_inconnu(pair: IpAddr, en_tetes: &HeaderMap, proxys: &[IpNet]) -> bool {
    en_tetes.contains_key(EN_TETE) && !est_declare(proxys, pair.to_canonical())
}

/// Un avertissement qui ne s'écrit qu'une fois.
struct UneFois(AtomicBool);

impl UneFois {
    const fn new() -> Self {
        Self(AtomicBool::new(false))
    }

    /// Nomme l'émetteur, jamais une valeur reçue.
    fn avertir(&self, emetteur: IpAddr) {
        if !self.0.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "une demande porte X-Forwarded-For, mais son émetteur ({emetteur}) n'est pas \
                 dans KESH_TRUSTED_PROXIES. Si c'est votre proxy, déclarez-le ; sinon, ne \
                 changez rien."
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;
    use crate::config::tests::LogCapture;

    const PROXY: &str = "172.18.0.1";

    fn ip(texte: &str) -> IpAddr {
        texte.parse().unwrap()
    }

    fn proxys(entrees: &[&str]) -> Vec<IpNet> {
        entrees.iter().map(|e| e.parse().unwrap()).collect()
    }

    /// Une ligne d'en-tête par valeur.
    fn transmis<V: AsRef<[u8]>>(lignes: &[V]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for ligne in lignes {
            h.append(EN_TETE, HeaderValue::from_bytes(ligne.as_ref()).unwrap());
        }
        h
    }

    /// Le client d'une demande venue de [`PROXY`], déclaré avec 10.0.0.0/24.
    fn par_le_proxy<V: AsRef<[u8]>>(lignes: &[V]) -> IpAddr {
        let declares = proxys(&["172.18.0.1/32", "10.0.0.0/24"]);
        client(ip(PROXY), &transmis(lignes), &declares)
    }

    #[test]
    fn sans_proxy_declare_l_en_tete_est_ignore() {
        let h = transmis(&["203.0.113.7"]);
        assert_eq!(client(ip(PROXY), &h, &[]), ip(PROXY));
        let ailleurs = proxys(&["172.18.0.2/32"]);
        assert_eq!(client(ip(PROXY), &h, &ailleurs), ip(PROXY));
    }

    #[test]
    fn un_proxy_declare_donne_le_client() {
        assert_eq!(par_le_proxy(&["203.0.113.7"]), ip("203.0.113.7"));
        assert_eq!(par_le_proxy(&[" 2001:db8::7\t"]), ip("2001:db8::7"));
        // Une connexion en IPv4 mappée vient du même proxy.
        let mappee = client(
            ip("::ffff:172.18.0.1"),
            &transmis(&["::ffff:203.0.113.7"]),
            &proxys(&["172.18.0.1/32"]),
        );
        assert_eq!(mappee, ip("203.0.113.7"));
        let mut autres = HeaderMap::new();
        autres.insert("x-real-ip", HeaderValue::from_static("203.0.113.7"));
        autres.insert("forwarded", HeaderValue::from_static("for=203.0.113.7"));
        let declare = proxys(&["172.18.0.1/32"]);
        assert_eq!(client(ip(PROXY), &autres, &declare), ip(PROXY));
    }

    #[test]
    fn deux_proxys_en_chaine_rendent_le_client() {
        let attendu = ip("203.0.113.7");
        assert_eq!(par_le_proxy(&["203.0.113.7, 10.0.0.2"]), attendu);
        assert_eq!(par_le_proxy(&["203.0.113.7", "10.0.0.2"]), attendu);
        let deux_lignes = ["198.51.100.1, 203.0.113.7", "10.0.0.3, 10.0.0.2"];
        assert_eq!(par_le_proxy(&deux_lignes), attendu);
    }

    #[test]
    fn ce_qui_est_a_gauche_du_client_ne_se_lit_pas() {
        let gauches: [&[u8]; 4] = [b"198.51.100.1", b"unknown", b"", b"\xe9"];
        for gauche in gauches {
            let meme_ligne = [gauche, b", 203.0.113.7"].concat();
            assert_eq!(par_le_proxy(&[meme_ligne]), ip("203.0.113.7"), "{gauche:?}");
            let a_part = [gauche, b"203.0.113.7"];
            assert_eq!(par_le_proxy(&a_part), ip("203.0.113.7"), "{gauche:?}");
        }
    }

    #[test]
    fn une_entree_illisible_atteinte_rend_le_dernier_proxy() {
        let illisibles: [&[u8]; 5] = [b"unknown", b"203.0.113.7:4431", b"[::1]", b"", b"\xe9"];
        for illisible in illisibles {
            assert_eq!(par_le_proxy(&[illisible]), ip(PROXY), "{illisible:?}");
            let apres_un_proxy = [b"203.0.113.7, ", illisible, b", 10.0.0.2"].concat();
            let lu = par_le_proxy(&[apres_un_proxy]);
            assert_eq!(lu, ip("10.0.0.2"), "{illisible:?}");
        }
        assert_eq!(par_le_proxy::<&str>(&[]), ip(PROXY), "en-tête absent");
    }

    #[test]
    fn une_chaine_de_proxys_rend_le_plus_a_gauche() {
        assert_eq!(par_le_proxy(&["10.0.0.3, 10.0.0.2"]), ip("10.0.0.3"));
        assert_eq!(par_le_proxy(&["10.0.0.3", "10.0.0.2"]), ip("10.0.0.3"));
    }

    #[test]
    fn une_ipv6_se_compte_par_reseau_64() {
        let directe = |a: &str| AdresseClient::lire(ip(a), &HeaderMap::new(), &[]);
        let transmise =
            |a: &str| AdresseClient::lire(ip(PROXY), &transmis(&[a]), &proxys(&["172.18.0.1/32"]));
        let une = directe("2001:db8:1:2::1");
        assert_eq!(
            une.adresse,
            ip("2001:db8:1:2::1"),
            "l'adresse reste entière"
        );
        assert_eq!(une.cle, directe("2001:db8:1:2:a:b:c:d").cle);
        assert_eq!(une.cle, transmise("2001:db8:1:2::9").cle);
        assert_ne!(une.cle, directe("2001:db8:1:3::1").cle);

        let v4 = directe("203.0.113.7");
        assert_eq!(v4.cle, directe("::ffff:203.0.113.7").cle);
        assert_eq!(v4.cle, transmise("::ffff:203.0.113.7").cle);
        assert_ne!(v4.cle, directe("::ffff:203.0.113.8").cle);
    }

    #[test]
    fn l_avertissement_ne_part_qu_une_fois() {
        let une_fois = UneFois::new();
        let ((), journal) = LogCapture::pendant(|| {
            for _ in 0..10 {
                une_fois.avertir(ip(PROXY));
            }
        });
        assert_eq!(journal.matches("KESH_TRUSTED_PROXIES").count(), 1);
        assert!(journal.contains("WARN"), "{journal}");
        assert!(journal.contains(&format!("({PROXY})")), "{journal}");
    }

    #[test]
    fn pas_d_avertissement_sans_en_tete_ni_depuis_un_proxy_declare() {
        let declare = proxys(&["172.18.0.0/16"]);
        let avec = transmis(&["203.0.113.7"]);
        let inconnu = ip("192.0.2.9");
        assert!(!en_tete_d_un_inconnu(inconnu, &HeaderMap::new(), &declare));
        assert!(!en_tete_d_un_inconnu(ip(PROXY), &avec, &declare));
        let mappee = ip("::ffff:172.18.0.1");
        assert!(!en_tete_d_un_inconnu(mappee, &avec, &declare));
        assert!(en_tete_d_un_inconnu(inconnu, &avec, &declare));
        assert!(en_tete_d_un_inconnu(inconnu, &avec, &[]));
    }

    /// `avertir` ne reçoit que l'émetteur ; le binaire `adresse_client_avertissement`
    /// le confirme par une route réelle.
    #[test]
    fn l_avertissement_ne_cite_aucune_valeur_recue() {
        let ((), journal) = LogCapture::pendant(|| {
            if en_tete_d_un_inconnu(ip(PROXY), &transmis(&["203.0.113.7"]), &[]) {
                UneFois::new().avertir(ip(PROXY));
            }
        });
        assert!(journal.contains(PROXY), "témoin : {journal}");
        assert!(!journal.contains("203.0.113.7"), "{journal}");
    }
}
