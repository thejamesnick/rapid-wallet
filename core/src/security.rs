use solana_sdk::pubkey::Pubkey;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

// ── Spending Limits ──────────────────────────────────

/// Tracks spending per token (SOL or any SPL token) and enforces caps.
/// Key = token mint address. SOL uses a special "SOL" key.
pub struct SpendingLimits {
    daily_limits: Mutex<HashMap<Pubkey, f64>>, // mint -> daily cap in token units
    weekly_limits: Mutex<HashMap<Pubkey, f64>>, // mint -> weekly cap
    daily_spent: Mutex<Vec<(Instant, Pubkey, f64)>>, // (when, mint, amount)
    weekly_spent: Mutex<Vec<(Instant, Pubkey, f64)>>,
}

// Well-known mint addresses (inside lazy_static, no doc comments allowed)
lazy_static::lazy_static! {
    static ref SOL_MINT: Pubkey = Pubkey::from_str("So11111111111111111111111111111111111111112").unwrap();
    // USDC on Solana mainnet
    static ref USDC_MINT: Pubkey = Pubkey::from_str("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();
    // USDT on Solana mainnet
    static ref USDT_MINT: Pubkey = Pubkey::from_str("Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB").unwrap();
}

impl SpendingLimits {
    pub fn new() -> Self {
        Self {
            daily_limits: Mutex::new(HashMap::new()),
            weekly_limits: Mutex::new(HashMap::new()),
            daily_spent: Mutex::new(Vec::new()),
            weekly_spent: Mutex::new(Vec::new()),
        }
    }

    /// Set a daily limit for a specific token (SOL or any SPL mint).
    /// amount is in token units (e.g. 1.0 SOL, 100.0 USDC).
    pub fn set_daily_limit(&self, mint: &Pubkey, amount: f64) {
        self.daily_limits.lock().unwrap().insert(*mint, amount);
    }

    /// Set a weekly limit for a specific token.
    pub fn set_weekly_limit(&self, mint: &Pubkey, amount: f64) {
        self.weekly_limits.lock().unwrap().insert(*mint, amount);
    }

    /// Remove all limits for a token.
    pub fn remove_limits(&self, mint: &Pubkey) {
        self.daily_limits.lock().unwrap().remove(mint);
        self.weekly_limits.lock().unwrap().remove(mint);
    }

    /// Check if spending `amount` of `mint` would exceed any limit.
    /// mint = SOL_MINT for SOL, or any SPL token mint address.
    pub fn check(&self, mint: &Pubkey, amount: f64) -> Result<(), String> {
        let now = Instant::now();

        if let Some(limit) = self.daily_limits.lock().unwrap().get(mint) {
            let mut spent = self.daily_spent.lock().unwrap();
            spent.retain(|(t, m, _)| {
                now.duration_since(*t) < Duration::from_secs(86400) && m == mint
            });
            let total: f64 = spent
                .iter()
                .filter(|(_, m, _)| m == mint)
                .map(|(_, _, a)| a)
                .sum();
            if total + amount > *limit {
                return Err(format!("Daily limit exceeded: {} tokens", limit));
            }
        }

        if let Some(limit) = self.weekly_limits.lock().unwrap().get(mint) {
            let mut spent = self.weekly_spent.lock().unwrap();
            spent.retain(|(t, m, _)| {
                now.duration_since(*t) < Duration::from_secs(604800) && m == mint
            });
            let total: f64 = spent
                .iter()
                .filter(|(_, m, _)| m == mint)
                .map(|(_, _, a)| a)
                .sum();
            if total + amount > *limit {
                return Err(format!("Weekly limit exceeded: {} tokens", limit));
            }
        }

        Ok(())
    }

    /// Record a spend after a successful transaction.
    pub fn record_spend(&self, mint: &Pubkey, amount: f64) {
        let now = Instant::now();
        self.daily_spent.lock().unwrap().push((now, *mint, amount));
        self.weekly_spent.lock().unwrap().push((now, *mint, amount));
    }
}

impl Default for SpendingLimits {
    fn default() -> Self {
        let limits = Self::new();
        limits.set_daily_limit(&SOL_MINT, 1.0);
        limits.set_weekly_limit(&SOL_MINT, 5.0);
        limits.set_daily_limit(&USDC_MINT, 100.0);
        limits.set_weekly_limit(&USDC_MINT, 500.0);
        limits.set_daily_limit(&USDT_MINT, 100.0);
        limits.set_weekly_limit(&USDT_MINT, 500.0);
        limits
    }
}

// ── Program Allowlist ────────────────────────────────

lazy_static::lazy_static! {
    static ref ALLOWED_PROGRAMS: std::sync::RwLock<HashSet<Pubkey>> = {
        let mut set = HashSet::new();
        // System Program — SOL transfers
        set.insert(Pubkey::from_str("11111111111111111111111111111111").unwrap());
        // SPL Token — all token transfers
        set.insert(Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").unwrap());
        // Associated Token Account
        set.insert(Pubkey::from_str("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL").unwrap());
        std::sync::RwLock::new(set)
    };
}

pub fn is_program_allowed(program_id: &Pubkey) -> bool {
    ALLOWED_PROGRAMS.read().unwrap().contains(program_id)
}

/// Add a program to the allowlist at runtime.
/// Call during app init for app-specific programs.
pub fn allow_program(program_id: Pubkey) {
    ALLOWED_PROGRAMS.write().unwrap().insert(program_id);
}

// ── Rate Limiter ─────────────────────────────────────

pub struct RateLimiter {
    pub max_signatures_per_minute: u32,
    timestamps: Mutex<Vec<Instant>>,
}

impl RateLimiter {
    pub fn new(max_per_minute: u32) -> Self {
        Self {
            max_signatures_per_minute: max_per_minute,
            timestamps: Mutex::new(Vec::new()),
        }
    }

    pub fn check(&self) -> Result<(), &'static str> {
        let now = Instant::now();
        let mut timestamps = self.timestamps.lock().unwrap();
        timestamps.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        if timestamps.len() >= self.max_signatures_per_minute as usize {
            return Err("Rate limit exceeded");
        }
        timestamps.push(now);
        Ok(())
    }

    pub fn remaining(&self) -> u32 {
        let now = Instant::now();
        let mut timestamps = self.timestamps.lock().unwrap();
        timestamps.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        self.max_signatures_per_minute
            .saturating_sub(timestamps.len() as u32)
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sol_spending_allows_small() {
        let limits = SpendingLimits::default();
        assert!(limits.check(&SOL_MINT, 0.5).is_ok());
    }

    #[test]
    fn test_sol_spending_blocks_large() {
        let limits = SpendingLimits::new();
        limits.set_daily_limit(&SOL_MINT, 1.0);
        assert!(limits.check(&SOL_MINT, 1.5).is_err());
    }

    #[test]
    fn test_sol_spending_cumulative() {
        let limits = SpendingLimits::new();
        limits.set_daily_limit(&SOL_MINT, 2.0);
        limits.check(&SOL_MINT, 1.0).unwrap();
        limits.record_spend(&SOL_MINT, 1.0);
        assert!(limits.check(&SOL_MINT, 1.5).is_err());
    }

    #[test]
    fn test_usdc_spending() {
        let limits = SpendingLimits::new();
        limits.set_daily_limit(&USDC_MINT, 50.0);
        assert!(limits.check(&USDC_MINT, 30.0).is_ok());
        limits.record_spend(&USDC_MINT, 30.0);
        assert!(limits.check(&USDC_MINT, 30.0).is_err()); // 30 + 30 > 50
    }

    #[test]
    fn test_separate_token_tracking() {
        let limits = SpendingLimits::new();
        limits.set_daily_limit(&SOL_MINT, 1.0);
        limits.set_daily_limit(&USDC_MINT, 100.0);
        // Spending SOL doesn't affect USDC limit
        limits.check(&SOL_MINT, 0.5).unwrap();
        limits.record_spend(&SOL_MINT, 0.5);
        assert!(limits.check(&USDC_MINT, 90.0).is_ok());
    }

    #[test]
    fn test_no_limits_allows_anything() {
        let limits = SpendingLimits::new();
        assert!(limits.check(&SOL_MINT, 1000.0).is_ok());
    }

    #[test]
    fn test_allowlist_system_program() {
        let sys = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        assert!(is_program_allowed(&sys));
    }

    #[test]
    fn test_allowlist_blocks_unknown() {
        let unknown = Pubkey::new_unique();
        assert!(!is_program_allowed(&unknown));
    }

    #[test]
    fn test_rate_limiter_blocks_excess() {
        let limiter = RateLimiter::new(3);
        assert!(limiter.check().is_ok());
        assert!(limiter.check().is_ok());
        assert!(limiter.check().is_ok());
        assert!(limiter.check().is_err());
    }

    #[test]
    fn test_rate_limiter_remaining() {
        let limiter = RateLimiter::new(5);
        assert_eq!(limiter.remaining(), 5);
        limiter.check().unwrap();
        assert_eq!(limiter.remaining(), 4);
    }
}
