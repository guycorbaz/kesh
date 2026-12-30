//! Rate limiter en mémoire.
//!
//! Compteur par clé avec fenêtre glissante et blocage temporaire.
//!
//! ## Les essais de mot de passe
//!
//! La connexion (clé : l'adresse) et le changement de mot de passe (clé :
//! l'utilisateur et l'adresse) suivent la même règle. L'adresse est une
//! [`CleAdresse`](super::adresse_client::CleAdresse) : le client réel derrière un
//! proxy déclaré, une IPv6 par réseau `/64`.
//! - un essai prend une **place** ([`RateLimiter::enter`]) tant que les échecs
//!   récents et les essais en cours restent sous la limite ;
//! - seul un échec ([`AttemptSlot::fail`]) se compte, et peut bloquer la clé ;
//!   une place lâchée sans verdict se rend, sans rien compter ;
//! - un échec porte le compte visé, s'il existe, et une réussite n'efface que
//!   les échecs de ce compte ([`RateLimiter::forget_failures_of`]).
//!
//! Générique sur la clé (Story 20-3b1) : l'envoi de factures par e-mail compte par
//! `(company_id, user_id)`. Le défaut `K = IpAddr` ne sert plus qu'aux tests
//! unitaires.
//!
//! Utilise `std::sync::Mutex` (pas `tokio::sync::Mutex`) — le lock
//! est toujours relâché avant tout `.await`.

use std::collections::HashMap;
use std::hash::Hash;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::config::Config;

/// Une tentative comptée.
#[derive(Debug)]
struct Attempt {
    at: Instant,
    /// Le compte visé, quand la tentative en désigne un.
    account: Option<i64>,
}

/// Enregistrement des tentatives pour une clé donnée.
#[derive(Debug, Default)]
struct AttemptRecord {
    /// Tentatives comptées dans la fenêtre glissante.
    attempts: Vec<Attempt>,
    /// Si présent, la clé est bloquée jusqu'à cet instant.
    blocked_until: Option<Instant>,
    /// Essais entrés par [`RateLimiter::enter`], sans verdict encore.
    in_flight: u32,
}

impl AttemptRecord {
    fn is_blocked(&self, now: Instant) -> bool {
        self.blocked_until.is_some_and(|until| now < until)
    }

    /// Les tentatives de la fenêtre. `Instant` est monotone depuis le
    /// démarrage de la machine : `None` veut dire que la fenêtre n'est pas
    /// encore entamée, et toutes les tentatives comptent.
    fn recent_count(&self, window_start: Option<Instant>) -> u32 {
        self.attempts
            .iter()
            .filter(|t| window_start.is_none_or(|ws| t.at >= ws))
            .count() as u32
    }
}

/// Erreur retournée quand une clé est bloquée.
#[derive(Debug)]
pub struct RateLimitReject {
    /// Nombre de secondes avant déblocage.
    pub retry_after_secs: u64,
}

/// Rate limiter par clé (`IpAddr` par défaut), protégé par un `std::sync::Mutex`.
///
/// Injecté dans `AppState` et partagé entre tous les handlers.
/// Le nettoyage des entrées expirées est paresseux (lazy) : exécuté
/// avant chaque contrôle (`check_rate_limit`, `check_and_record`, `enter`) pour éviter les faux blocages.
pub struct RateLimiter<K = IpAddr> {
    inner: Mutex<HashMap<K, AttemptRecord>>,
    max_attempts: u32,
    window: std::time::Duration,
    block_duration: std::time::Duration,
}

impl<K: Eq + Hash + Copy> RateLimiter<K> {
    /// Crée un `RateLimiter` à partir de la configuration.
    pub fn new(config: &Config) -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
            max_attempts: config.rate_limit_max_attempts,
            window: config
                .rate_limit_window
                .to_std()
                .unwrap_or(std::time::Duration::from_secs(900)),
            block_duration: config
                .rate_limit_block_duration
                .to_std()
                .unwrap_or(std::time::Duration::from_secs(1800)),
        }
    }

    /// Story 17-4c (DC5) — Crée un `RateLimiter` avec des seuils explicites,
    /// indépendants de la `Config` login. Utilisé pour l'instance dédiée recovery
    /// (`rate_limiter_recovery`, 5 req / 15 min / blocage 30 min hardcodés) afin
    /// de ne pas muter un `Config` cloné juste pour surcharger 3 champs.
    pub fn with_thresholds(
        max_attempts: u32,
        window: std::time::Duration,
        block_duration: std::time::Duration,
    ) -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
            max_attempts,
            window,
            block_duration,
        }
    }

    /// Nettoyage lazy (sous lock) : supprime les entrées dont le blocage ET la
    /// fenêtre sont tous deux expirés. Une clé qui a un essai en cours reste.
    fn purge_expired(&self, map: &mut HashMap<K, AttemptRecord>, now: Instant) {
        let cutoff = self.block_duration + self.window;
        map.retain(|_, record| {
            if let Some(blocked_until) = record.blocked_until {
                if now >= blocked_until {
                    // Blocage expiré → vérifier si les tentatives sont aussi expirées
                    record.blocked_until = None;
                    record.attempts.clear();
                    return record.in_flight > 0; // expirée, sauf essai en cours
                }
                return true; // still blocked
            }
            // Pas bloqué : garder si la dernière tentative est dans la fenêtre
            record.in_flight > 0
                || record
                    .attempts
                    .last()
                    .is_some_and(|t| now.duration_since(t.at) < cutoff)
        });
    }

    /// Vérification du blocage et du seuil (sous lock) — logique partagée entre
    /// [`Self::check_rate_limit`], [`Self::check_and_record`] et [`Self::enter`].
    fn check_locked(
        &self,
        map: &HashMap<K, AttemptRecord>,
        key: K,
        now: Instant,
    ) -> Result<(), RateLimitReject> {
        let record = match map.get(&key) {
            Some(r) => r,
            None => return Ok(()),
        };

        // Vérifier le blocage actif
        if let Some(blocked_until) = record.blocked_until
            && now < blocked_until
        {
            let remaining = blocked_until.duration_since(now);
            return Err(RateLimitReject {
                retry_after_secs: remaining.as_secs().max(1),
            });
        }

        // Compter les tentatives dans la fenêtre. Pass 2 17-4c ECH2-M1 :
        // `Instant` est monotonic-depuis-boot — `now - window` paniquerait si la
        // machine a démarré il y a moins de `window` (réaliste : autostart
        // Docker post-reboot NAS). Fenêtre pas encore entamée → toutes les
        // tentatives comptent.
        let window_start = now.checked_sub(self.window);
        let recent_count = record.recent_count(window_start);

        if recent_count >= self.max_attempts {
            // Ne devrait pas arriver ici (le blocage est posé dans record_locked),
            // mais défense en profondeur.
            return Err(RateLimitReject {
                retry_after_secs: self.block_duration.as_secs().max(1),
            });
        }

        Ok(())
    }

    /// Enregistrement d'une tentative (sous lock) — logique partagée par tous
    /// les chemins qui comptent. Sur une clé bloquée, rien ne change : ni
    /// tentative de plus, ni blocage repoussé.
    fn record_locked(
        &self,
        map: &mut HashMap<K, AttemptRecord>,
        key: K,
        account: Option<i64>,
        now: Instant,
    ) {
        let record = map.entry(key).or_default();
        if record.is_blocked(now) {
            return;
        }
        // Un blocage échu emporte ses échecs, comme au nettoyage.
        if record.blocked_until.take().is_some() {
            record.attempts.clear();
        }

        // Purger les tentatives hors fenêtre (cf. note `checked_sub` dans
        // `check_locked` — pas de soustraction directe d'`Instant`).
        let window_start = now.checked_sub(self.window);
        record
            .attempts
            .retain(|t| window_start.is_none_or(|ws| t.at >= ws));

        record.attempts.push(Attempt { at: now, account });

        if record.attempts.len() as u32 >= self.max_attempts {
            record.blocked_until = Some(now + self.block_duration);
        }
    }

    /// Vérifie si la clé est autorisée à faire une tentative. Les essais en cours
    /// n'y comptent pas : seule [`Self::enter`] les compte.
    ///
    /// Effectue d'abord un nettoyage lazy des entrées expirées,
    /// puis vérifie le blocage et le seuil de tentatives.
    ///
    /// Retourne `Ok(())` si autorisé, `Err(RateLimitReject)` si bloqué.
    pub fn check_rate_limit(&self, key: K) -> Result<(), RateLimitReject> {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        self.purge_expired(&mut map, now);
        self.check_locked(&map, key, now)
    }

    /// Enregistre une tentative échouée pour une clé, sans compte visé.
    ///
    /// Si le seuil est atteint, la clé est bloquée pour `block_duration`.
    pub fn record_failed_attempt(&self, key: K) {
        self.record_failure(key, None);
    }

    /// Enregistre l'échec d'un essai qui ne tient plus de place, avec le compte
    /// visé. Sans effet sur une clé déjà bloquée.
    pub fn record_failure(&self, key: K, account: Option<i64>) {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        self.record_locked(&mut map, key, account, Instant::now());
    }

    /// Demande une place pour un essai : accordée si la clé n'est pas bloquée et
    /// si ses échecs récents et ses essais en cours restent sous la limite.
    ///
    /// Refus : l'attente est celle du blocage, ou une seconde quand ce sont les
    /// essais en cours qui occupent les places.
    pub fn enter(self: &Arc<Self>, key: K) -> Result<AttemptSlot<K>, RateLimitReject> {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        self.purge_expired(&mut map, now);
        self.check_locked(&map, key, now)?;
        let window_start = now.checked_sub(self.window);
        let record = map.entry(key).or_default();
        if record.recent_count(window_start) + record.in_flight >= self.max_attempts {
            return Err(RateLimitReject {
                retry_after_secs: 1,
            });
        }
        record.in_flight += 1;
        Ok(AttemptSlot {
            limiter: Arc::clone(self),
            key,
            held: true,
        })
    }

    /// Efface les échecs du compte `account` pour cette clé. Les autres échecs,
    /// les essais en cours et un blocage déjà posé restent.
    pub fn forget_failures_of(&self, key: K, account: i64) {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(record) = map.get_mut(&key) {
            record.attempts.retain(|t| t.account != Some(account));
        }
    }

    /// Story 17-4c Pass 1 (P8) — « check puis record » **atomique** sous un seul
    /// verrou, pour la sémantique always-200 du recovery (chaque requête
    /// consomme un slot, jamais `reset`). Ferme la fenêtre entre
    /// `check_rate_limit` et `record_failed_attempt` où un burst concurrent de
    /// la même IP pouvait dépasser le seuil. Une requête rejetée (IP bloquée)
    /// ne consomme PAS de slot — identique à la séquence deux-appels remplacée.
    pub fn check_and_record(&self, key: K) -> Result<(), RateLimitReject> {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        self.purge_expired(&mut map, now);
        self.check_locked(&map, key, now)?;
        self.record_locked(&mut map, key, None, now);
        Ok(())
    }

    /// Story 21-5b — nombre de slots restants dans la fenêtre pour une clé, **sans
    /// consommer** (pré-check de capacité avant un envoi par lot, pour éviter un blocage
    /// à mi-course). Retourne `0` si la clé est actuellement bloquée. Calcul
    /// `max_attempts - recent_count` (borné ≥ 0 via `saturating_sub`).
    pub fn remaining_slots(&self, key: K) -> u32 {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        self.purge_expired(&mut map, now);
        let record = match map.get(&key) {
            Some(r) => r,
            None => return self.max_attempts,
        };
        if let Some(blocked_until) = record.blocked_until
            && now < blocked_until
        {
            return 0;
        }
        let window_start = now.checked_sub(self.window);
        let recent_count = record.recent_count(window_start);
        self.max_attempts.saturating_sub(recent_count)
    }

    /// Story 21-5b (code review Pass 1) — délai réaliste avant qu'un slot ne se
    /// libère pour `key`, **sans consommer**. Complète [`Self::remaining_slots`] :
    /// celui-ci dit *combien* de slots restent, celui-là *quand* attendre si le
    /// compte est insuffisant.
    ///
    /// Délai avant que **`needed` slots** soient simultanément disponibles pour `key`.
    ///
    /// - Clé bloquée → durée de blocage restante (jusqu'à `block_duration`).
    /// - Assez de slots déjà libres → `0`.
    /// - Sinon → secondes avant que la `deficit`-ième plus ancienne tentative ne sorte
    ///   de la fenêtre, `deficit` = `needed - remaining`. C'est à cet instant, et pas
    ///   avant, que la capacité atteint `needed`.
    ///
    /// **`needed` est requis** : ne renvoyer que « quand UN slot se libère » sous-estime
    /// dès qu'il en manque plusieurs, et un client obéissant réessaie alors trop tôt,
    /// se reprend un 429, et recommence autant de fois qu'il manque de slots (review
    /// Pass 4). Un `needed` supérieur à `max_attempts` est insatisfiable par nature :
    /// l'appelant doit l'écarter en amont (cf. [`Self::max_attempts`]) plutôt que de
    /// demander un délai qui n'existe pas — ce cas renvoie ici la sortie de la
    /// tentative la plus ancienne, faute de mieux.
    pub fn retry_after_secs(&self, key: K, needed: u32) -> u64 {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let now = Instant::now();
        self.purge_expired(&mut map, now);
        let record = match map.get(&key) {
            Some(r) => r,
            None => return 0,
        };
        if let Some(blocked_until) = record.blocked_until
            && now < blocked_until
        {
            return blocked_until.duration_since(now).as_secs().max(1);
        }
        // Cf. note `checked_sub` dans `check_locked` : `Instant` est monotonic-depuis-boot.
        // Fenêtre pas encore entamée → aucune tentative n'en sort avant `window`.
        let window_start = match now.checked_sub(self.window) {
            Some(ws) => ws,
            None => return self.window.as_secs().max(1),
        };
        let mut in_window: Vec<Instant> = record
            .attempts
            .iter()
            .map(|t| t.at)
            .filter(|t| *t >= window_start)
            .collect();
        let remaining = self.max_attempts.saturating_sub(in_window.len() as u32);
        if remaining >= needed {
            return 0;
        }
        in_window.sort_unstable();
        // Libérer `deficit` slots = attendre la sortie de fenêtre de la `deficit`-ième
        // plus ancienne tentative. `deficit >= 1` ici (remaining < needed).
        let deficit = (needed - remaining) as usize;
        match in_window.get(deficit - 1) {
            Some(t) => (*t + self.window)
                .saturating_duration_since(now)
                .as_secs()
                .max(1),
            // `needed` dépasse `max_attempts` : insatisfiable (cf. doc). Faute de délai
            // correct, annoncer la sortie de la plus ancienne.
            None => in_window
                .last()
                .map(|t| {
                    (*t + self.window)
                        .saturating_duration_since(now)
                        .as_secs()
                        .max(1)
                })
                .unwrap_or(0),
        }
    }

    /// Story 21-5b (code review Pass 3) — plafond de tentatives par fenêtre.
    ///
    /// Exposé pour que l'envoi par lot distingue « attends que des slots se
    /// libèrent » (429) de « ce lot dépasse le quota, aucune attente n'y changera
    /// rien » (422) : la fenêtre ne libère jamais plus de `max_attempts` slots.
    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Réinitialise une clé : tous ses échecs et son blocage. Ses essais en cours
    /// restent comptés.
    pub fn reset(&self, key: K) {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(record) = map.get_mut(&key) {
            record.attempts.clear();
            record.blocked_until = None;
            if record.in_flight == 0 {
                map.remove(&key);
            }
        }
    }

    /// Story 17-4e (DE-2) — vide TOUTES les entrées (toutes IPs, blocages compris) ;
    /// seuls les essais en cours restent comptés.
    ///
    /// Support de test UNIQUEMENT : appelé par le `seed_handler` `/_test/seed`
    /// (lui-même monté seulement si `config.test_mode`) pour que chaque spec
    /// E2E reparte avec des limiters vierges — sans ça, le budget recovery
    /// (5 req / 15 min / IP, partagé forgot+reset) rend les re-runs locaux
    /// flaky. Aucun appelant en production.
    pub fn clear_all(&self) {
        let mut map = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        map.retain(|_, record| {
            record.attempts.clear();
            record.blocked_until = None;
            record.in_flight > 0
        });
    }
}

/// La place d'un essai en cours, prise par [`RateLimiter::enter`].
///
/// Lâchée, elle se rend sans rien compter : réussite, erreur, panique ou demande
/// abandonnée. Un échec se dit par [`Self::fail`].
#[must_use = "la place se rend dès que la valeur est lâchée"]
pub struct AttemptSlot<K: Eq + Hash + Copy = IpAddr> {
    limiter: Arc<RateLimiter<K>>,
    key: K,
    held: bool,
}

impl<K: Eq + Hash + Copy> AttemptSlot<K> {
    /// L'essai a échoué : la place se rend et l'échec se compte, d'un seul geste.
    pub fn fail(mut self, account: Option<i64>) {
        let limiter = Arc::clone(&self.limiter);
        let mut map = limiter.inner.lock().unwrap_or_else(|p| p.into_inner());
        self.release_locked(&mut map);
        limiter.record_locked(&mut map, self.key, account, Instant::now());
    }

    fn release_locked(&mut self, map: &mut HashMap<K, AttemptRecord>) {
        self.held = false;
        if let Some(record) = map.get_mut(&self.key) {
            record.in_flight = record.in_flight.saturating_sub(1);
        }
    }
}

impl<K: Eq + Hash + Copy> Drop for AttemptSlot<K> {
    fn drop(&mut self) {
        if self.held {
            let limiter = Arc::clone(&self.limiter);
            let mut map = limiter.inner.lock().unwrap_or_else(|p| p.into_inner());
            self.release_locked(&mut map);
        }
    }
}

// Clone is needed because AppState derives Clone.
// The inner Mutex is wrapped in an Arc at the AppState level.
impl<K> std::fmt::Debug for RateLimiter<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RateLimiter")
            .field("max_attempts", &self.max_attempts)
            .field("window", &self.window)
            .field("block_duration", &self.block_duration)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::test_helpers::make_test_config;

    fn make_rate_limiter(max: u32, window_secs: u64, block_secs: u64) -> RateLimiter {
        let mut config = make_test_config("admin", "password");
        config.rate_limit_max_attempts = max;
        config.rate_limit_window = chrono::TimeDelta::seconds(window_secs as i64);
        config.rate_limit_block_duration = chrono::TimeDelta::seconds(block_secs as i64);
        RateLimiter::new(&config)
    }

    #[test]
    fn allows_under_threshold() {
        let rl = make_rate_limiter(5, 60, 60);
        let ip: IpAddr = "10.0.0.1".parse().unwrap();

        for _ in 0..4 {
            assert!(rl.check_rate_limit(ip).is_ok());
            rl.record_failed_attempt(ip);
        }
        // 4 attempts, threshold is 5 → still allowed
        assert!(rl.check_rate_limit(ip).is_ok());
    }

    #[test]
    fn blocks_at_threshold() {
        let rl = make_rate_limiter(3, 60, 60);
        let ip: IpAddr = "10.0.0.2".parse().unwrap();

        for _ in 0..3 {
            rl.record_failed_attempt(ip);
        }

        let result = rl.check_rate_limit(ip);
        assert!(result.is_err());
        let reject = result.unwrap_err();
        assert!(reject.retry_after_secs > 0);
    }

    #[test]
    fn reset_clears_counter() {
        let rl = make_rate_limiter(3, 60, 60);
        let ip: IpAddr = "10.0.0.3".parse().unwrap();

        for _ in 0..2 {
            rl.record_failed_attempt(ip);
        }

        rl.reset(ip);

        // Counter reset → can do 3 more attempts before block
        for _ in 0..2 {
            rl.record_failed_attempt(ip);
        }
        assert!(rl.check_rate_limit(ip).is_ok());
    }

    #[test]
    fn two_ips_independent() {
        let rl = make_rate_limiter(2, 60, 60);
        let ip1: IpAddr = "10.0.0.4".parse().unwrap();
        let ip2: IpAddr = "10.0.0.5".parse().unwrap();

        for _ in 0..2 {
            rl.record_failed_attempt(ip1);
        }

        // ip1 blocked, ip2 still free
        assert!(rl.check_rate_limit(ip1).is_err());
        assert!(rl.check_rate_limit(ip2).is_ok());
    }

    #[test]
    fn unknown_ip_always_allowed() {
        let rl = make_rate_limiter(5, 60, 60);
        let ip: IpAddr = "10.0.0.99".parse().unwrap();
        assert!(rl.check_rate_limit(ip).is_ok());
    }

    #[test]
    fn with_thresholds_builds_independent_limiter() {
        use std::time::Duration;
        // Story 17-4c — instance recovery construite sans Config (seuils explicites).
        let rl =
            RateLimiter::with_thresholds(5, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.1.1".parse().unwrap();

        // Sémantique always-200 du flux forgot-password : on `record` à chaque
        // requête (jamais `reset`). Au 5e enregistrement, l'IP est bloquée.
        for _ in 0..4 {
            assert!(rl.check_rate_limit(ip).is_ok());
            rl.record_failed_attempt(ip);
        }
        // 4 slots consommés sur 5 → toujours autorisé.
        assert!(rl.check_rate_limit(ip).is_ok());
        rl.record_failed_attempt(ip);
        // 5e slot consommé → bloqué.
        let reject = rl.check_rate_limit(ip).unwrap_err();
        assert!(reject.retry_after_secs > 0);
    }

    #[test]
    fn check_and_record_atomic_blocks_at_threshold() {
        use std::time::Duration;
        // Story 17-4c Pass 1 (P8) — variante atomique : mêmes seuils que la
        // séquence check→record qu'elle remplace, requêtes 1..=5 passent,
        // la 6e est rejetée (et ne consomme pas de slot supplémentaire).
        let rl =
            RateLimiter::with_thresholds(5, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.2.1".parse().unwrap();

        for i in 1..=5 {
            assert!(
                rl.check_and_record(ip).is_ok(),
                "requête {i}/5 doit passer (slot consommé)"
            );
        }
        let reject = rl.check_and_record(ip).unwrap_err();
        assert!(reject.retry_after_secs > 0, "6e requête doit être bloquée");
        // Une IP distincte n'est pas affectée.
        let other: IpAddr = "10.0.2.2".parse().unwrap();
        assert!(rl.check_and_record(other).is_ok());
    }

    #[test]
    fn remaining_slots_decrements_and_zeroes_when_blocked() {
        use std::time::Duration;
        // Story 21-5b — pré-check de capacité pour le lot.
        let rl =
            RateLimiter::with_thresholds(3, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.5.1".parse().unwrap();
        assert_eq!(rl.remaining_slots(ip), 3, "clé inconnue → max_attempts");
        assert!(rl.check_and_record(ip).is_ok());
        assert_eq!(rl.remaining_slots(ip), 2, "1 consommé");
        assert!(rl.check_and_record(ip).is_ok());
        assert!(rl.check_and_record(ip).is_ok());
        assert_eq!(rl.remaining_slots(ip), 0, "seuil atteint → 0");
        assert!(rl.check_and_record(ip).is_err(), "bloqué");
        assert_eq!(rl.remaining_slots(ip), 0, "bloqué → 0 slot");
    }

    #[test]
    fn retry_after_secs_reflects_block_then_window() {
        use std::time::Duration;
        // Story 21-5b (review Pass 1) — le hint doit refléter la réalité, pas un `1` en dur.
        let rl =
            RateLimiter::with_thresholds(2, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.5.2".parse().unwrap();

        assert_eq!(
            rl.retry_after_secs(ip, 1),
            0,
            "clé inconnue → aucune tentative en fenêtre → capacité pleine"
        );

        // Seuil atteint → blocage : le hint suit block_duration, pas 1 s.
        assert!(rl.check_and_record(ip).is_ok());
        assert!(rl.check_and_record(ip).is_ok());
        assert_eq!(rl.remaining_slots(ip), 0, "seuil atteint");
        let hint = rl.retry_after_secs(ip, 1);
        assert!(
            (1790..=1800).contains(&hint),
            "bloqué → délai de blocage restant (~1800 s), obtenu {hint}"
        );
    }

    #[test]
    fn retry_after_secs_uses_window_when_not_blocked() {
        use std::time::Duration;
        // Slots insuffisants SANS blocage : le hint = sortie de fenêtre (cas du lot).
        let rl =
            RateLimiter::with_thresholds(5, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.5.3".parse().unwrap();
        assert!(rl.check_and_record(ip).is_ok());

        // 1 slot consommé sur 5 → 4 restants : un lot de 4 passe sans attendre.
        assert_eq!(rl.remaining_slots(ip), 4);
        assert_eq!(
            rl.retry_after_secs(ip, 4),
            0,
            "capacité suffisante → pas d'attente"
        );

        // Un lot de 5 demande 1 slot de plus → attendre la sortie de la tentative.
        let hint = rl.retry_after_secs(ip, 5);
        assert!(
            (890..=900).contains(&hint),
            "déficit 1 → sortie de la plus ancienne (~900 s), obtenu {hint}"
        );
    }

    #[test]
    fn retry_after_secs_accounts_for_multi_slot_deficit() {
        use std::time::Duration;
        // Review Pass 4 — le hint doit couvrir TOUS les slots manquants, pas seulement
        // le premier : sinon un client obéissant réessaie trop tôt et se reprend un 429
        // autant de fois qu'il manque de slots.
        let rl =
            RateLimiter::with_thresholds(5, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.5.4".parse().unwrap();

        // 4 tentatives espacées : la n-ième sort de la fenêtre à t_n + 900.
        for _ in 0..4 {
            assert!(rl.check_and_record(ip).is_ok());
        }
        assert_eq!(rl.remaining_slots(ip), 1);

        // Lot de 4 → il manque 3 slots → attendre la sortie de la 3e plus ancienne.
        // Les 4 tentatives étant quasi simultanées ici, les 3 hints sont ~900 s ; le
        // point testé est que le calcul indexe bien `deficit - 1` sans paniquer et
        // reste cohérent (jamais inférieur au hint d'un déficit plus petit).
        let hint_deficit_1 = rl.retry_after_secs(ip, 2);
        let hint_deficit_3 = rl.retry_after_secs(ip, 4);
        assert!(
            hint_deficit_3 >= hint_deficit_1,
            "un déficit plus grand ne peut pas se résoudre plus tôt : {hint_deficit_3} < {hint_deficit_1}"
        );
        assert!(
            (890..=900).contains(&hint_deficit_3),
            "déficit 3 → sortie de la 3e tentative (~900 s), obtenu {hint_deficit_3}"
        );

        // `needed` insatisfiable (> max_attempts) : pas de panique, hint borné.
        let hint_impossible = rl.retry_after_secs(ip, 99);
        assert!(
            (890..=900).contains(&hint_impossible),
            "needed > max_attempts → pas d'index out of bounds, obtenu {hint_impossible}"
        );
    }

    #[test]
    fn clear_all_unblocks_a_blocked_ip() {
        use std::time::Duration;
        // Story 17-4e (DE-2) — une IP bloquée redevient autorisée après clear_all.
        let rl =
            RateLimiter::with_thresholds(2, Duration::from_secs(900), Duration::from_secs(1800));
        let ip: IpAddr = "10.0.4.1".parse().unwrap();
        assert!(rl.check_and_record(ip).is_ok());
        assert!(rl.check_and_record(ip).is_ok());
        assert!(
            rl.check_and_record(ip).is_err(),
            "3e requête bloquée (seuil 2)"
        );

        rl.clear_all();
        assert!(
            rl.check_and_record(ip).is_ok(),
            "après clear_all, l'IP repart avec un compteur vierge"
        );
    }

    #[test]
    fn check_and_record_window_larger_than_uptime_does_not_panic() {
        use std::time::Duration;
        // Pass 3 17-4c — fenêtre immense ⇒ `now.checked_sub(window)` = `None`,
        // équivalent d'une machine bootée depuis moins de `window` (ECH2-M1).
        // Ne doit ni paniquer ni rejeter à tort : toutes les tentatives comptent
        // (branche `is_none_or` exercée dans check_locked ET record_locked).
        let rl = RateLimiter::with_thresholds(
            2,
            Duration::from_secs(u64::MAX / 4),
            Duration::from_secs(60),
        );
        let ip: IpAddr = "10.0.3.1".parse().unwrap();

        assert!(rl.check_and_record(ip).is_ok());
        assert!(rl.check_and_record(ip).is_ok());
        // Seuil 2 atteint → 3e requête bloquée (sans panique d'`Instant`).
        let reject = rl.check_and_record(ip).unwrap_err();
        assert!(reject.retry_after_secs > 0);
    }

    #[test]
    fn concurrent_same_ip_records_all_attempts() {
        use std::sync::Arc;
        use std::thread;

        let rl = Arc::new(make_rate_limiter(10, 60, 60));
        let ip: IpAddr = "10.0.0.50".parse().unwrap();

        // Spawn 10 threads, each recording one failed attempt
        let handles: Vec<_> = (0..10)
            .map(|_| {
                let rl = Arc::clone(&rl);
                thread::spawn(move || {
                    rl.record_failed_attempt(ip);
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }

        // After 10 concurrent attempts with threshold=10, should be blocked
        assert!(
            rl.check_rate_limit(ip).is_err(),
            "10 concurrent attempts should trigger block at threshold=10"
        );
    }

    // --- Les places et les échecs marqués ---

    fn adresse() -> IpAddr {
        "10.0.9.1".parse().unwrap()
    }

    fn limiteur(max: u32, window_ms: u64, block_ms: u64) -> Arc<RateLimiter> {
        Arc::new(RateLimiter::with_thresholds(
            max,
            std::time::Duration::from_millis(window_ms),
            std::time::Duration::from_millis(block_ms),
        ))
    }

    fn dormir(ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }

    #[test]
    fn les_places_tenues_ferment_la_porte_une_seconde_sans_bloquer() {
        let rl = limiteur(3, 900_000, 1_800_000);
        let mut places: Vec<_> = (0..3).map(|_| rl.enter(adresse()).unwrap()).collect();
        assert_eq!(rl.enter(adresse()).err().unwrap().retry_after_secs, 1);
        assert!(rl.check_rate_limit(adresse()).is_ok(), "aucun blocage");

        drop(places.pop());
        let rendue = rl.enter(adresse());
        assert!(rendue.is_ok(), "une place rendue laisse passer le suivant");
        assert!(rl.enter(adresse()).is_err());
    }

    #[test]
    fn echecs_et_places_s_additionnent_et_seul_l_echec_bloque() {
        let rl = limiteur(3, 900_000, 1_800_000);
        rl.enter(adresse()).unwrap().fail(Some(1));
        rl.enter(adresse()).unwrap().fail(None);
        let derniere = rl.enter(adresse()).unwrap();
        assert_eq!(rl.enter(adresse()).err().unwrap().retry_after_secs, 1);
        derniere.fail(Some(1));
        let refus = rl.enter(adresse()).err().unwrap();
        assert!(refus.retry_after_secs > 1_700, "le blocage : {refus:?}");
    }

    #[test]
    fn une_place_lachee_ne_compte_rien() {
        let rl = limiteur(1, 900_000, 1_800_000);
        for _ in 0..5 {
            drop(rl.enter(adresse()).unwrap());
        }
        assert_eq!(rl.remaining_slots(adresse()), 1);
    }

    #[test]
    fn oublier_les_echecs_d_un_compte_garde_les_autres() {
        let rl = limiteur(4, 900_000, 1_800_000);
        for compte in [Some(1), Some(2), None] {
            rl.enter(adresse()).unwrap().fail(compte);
        }
        rl.forget_failures_of(adresse(), 1);
        assert_eq!(rl.remaining_slots(adresse()), 2);
    }

    #[test]
    fn oublier_des_echecs_ne_leve_pas_un_blocage() {
        let rl = limiteur(2, 900_000, 1_800_000);
        for _ in 0..2 {
            rl.record_failure(adresse(), Some(1));
        }
        rl.forget_failures_of(adresse(), 1);
        assert!(rl.enter(adresse()).is_err());
    }

    #[test]
    fn un_echec_tardif_ne_repousse_pas_le_blocage() {
        let rl = limiteur(1, 900_000, 400);
        rl.record_failure(adresse(), Some(1));
        dormir(250);
        rl.record_failure(adresse(), Some(1));
        dormir(250);
        assert!(rl.enter(adresse()).is_ok(), "le premier terme est passé");
    }

    #[test]
    fn un_echec_apres_un_blocage_echu_repart_de_zero() {
        let rl = limiteur(2, 900_000, 50);
        rl.record_failure(adresse(), None);
        rl.record_failure(adresse(), None);
        dormir(100);
        rl.record_failure(adresse(), None);
        assert_eq!(rl.remaining_slots(adresse()), 1);
    }

    #[test]
    fn un_essai_en_cours_survit_au_nettoyage_et_a_la_remise_a_zero() {
        let rl = limiteur(1, 50, 50);
        let place = rl.enter(adresse()).unwrap();
        dormir(150);
        assert!(rl.enter(adresse()).is_err(), "après le nettoyage");
        rl.reset(adresse());
        assert!(rl.enter(adresse()).is_err(), "après reset");
        rl.clear_all();
        assert!(rl.enter(adresse()).is_err(), "après clear_all");
        // Un blocage qui expire pendant l'essai ne l'oublie pas non plus.
        rl.record_failure(adresse(), None);
        dormir(150);
        assert_eq!(rl.enter(adresse()).err().unwrap().retry_after_secs, 1);
        drop(place);
        assert!(rl.enter(adresse()).is_ok());
    }

    #[test]
    fn une_cle_sans_essai_ni_echec_recent_disparait() {
        let rl = limiteur(3, 50, 50);
        rl.enter(adresse()).unwrap().fail(Some(1));
        drop(rl.enter(adresse()).unwrap());
        dormir(150);
        let autre: IpAddr = "10.0.9.2".parse().unwrap();
        assert!(rl.check_rate_limit(autre).is_ok());
        assert!(rl.inner.lock().unwrap().is_empty());
    }
}
