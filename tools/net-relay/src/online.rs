//! In-memory presence tracker for players currently in the browser game.
//!
//! Each running game tab (`game.html` once the engine has started, single-player or network play
//! alike) holds an ephemeral 128-bit random identifier in memory and sends periodic heartbeats to
//! `POST /online`. Closing or leaving the game sends `leave <id>`. The landing page reads the
//! current total from `GET /online`.
//!
//! Nothing is persisted to disk and no client identifier is ever exposed. Capacity is bounded both
//! globally and per client IP so a single address cannot inflate the counter or exhaust memory.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a tab remains counted without another heartbeat (the browser sends one every 30 s).
pub const ONLINE_TTL: Duration = Duration::from_secs(75);

/// Hard ceiling on tracked sessions across the deployment (~200 KB of state at capacity).
pub const MAX_ONLINE_SESSIONS: usize = 4096;

/// Maximum accepted payload size on `POST /online` (`"active "` + 32 hex chars + whitespace is 40 B).
pub const MAX_ONLINE_BODY: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Active(u128),
    Leave(u128),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    GlobalLimit,
    PerIpLimit,
}

impl Reject {
    pub fn name(self) -> &'static str {
        match self {
            Reject::GlobalLimit => "online global slots",
            Reject::PerIpLimit => "online per-ip slots",
        }
    }
}

struct Session {
    ip: IpAddr,
    expires: Instant,
}

pub struct OnlineTracker {
    sessions: Mutex<HashMap<u128, Session>>,
    max_per_ip: usize,
    max_total: usize,
    ttl: Duration,
}

impl OnlineTracker {
    pub fn new(max_per_ip: usize) -> Self {
        Self::with_limits(max_per_ip, MAX_ONLINE_SESSIONS, ONLINE_TTL)
    }

    pub fn with_limits(max_per_ip: usize, max_total: usize, ttl: Duration) -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            max_per_ip: max_per_ip.max(1),
            max_total: max_total.max(1),
            ttl,
        }
    }

    /// Prune expired sessions and return the current number of active players.
    pub fn count(&self, now: Instant) -> usize {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut sessions, now);
        sessions.len()
    }

    /// Register or refresh one tab's presence.
    pub fn heartbeat(&self, id: u128, ip: IpAddr, now: Instant) -> Result<usize, Reject> {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut sessions, now);
        let expires = now + self.ttl;

        if let Some(existing) = sessions.get(&id) {
            if existing.ip == ip {
                if let Some(entry) = sessions.get_mut(&id) {
                    entry.expires = expires;
                }
                return Ok(sessions.len());
            }
            // Allow an existing secret token to survive a client network handoff only if the new
            // address still has room in its per-IP quota.
            let ip_count = sessions.values().filter(|s| s.ip == ip).count();
            if ip_count >= self.max_per_ip {
                return Err(Reject::PerIpLimit);
            }
            if let Some(entry) = sessions.get_mut(&id) {
                entry.ip = ip;
                entry.expires = expires;
            }
            return Ok(sessions.len());
        }

        if sessions.len() >= self.max_total {
            return Err(Reject::GlobalLimit);
        }
        let ip_count = sessions.values().filter(|s| s.ip == ip).count();
        if ip_count >= self.max_per_ip {
            return Err(Reject::PerIpLimit);
        }
        sessions.insert(id, Session { ip, expires });
        Ok(sessions.len())
    }

    /// Remove one tab's presence immediately on exit or tab close.
    pub fn leave(&self, id: u128, now: Instant) -> usize {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut sessions, now);
        sessions.remove(&id);
        Self::maybe_shrink(&mut sessions);
        sessions.len()
    }

    fn prune(sessions: &mut HashMap<u128, Session>, now: Instant) {
        let before = sessions.len();
        sessions.retain(|_, session| session.expires > now);
        if sessions.len() < before {
            Self::maybe_shrink(sessions);
        }
    }

    fn maybe_shrink(sessions: &mut HashMap<u128, Session>) {
        if sessions.capacity() > 64 && sessions.len() * 4 < sessions.capacity() {
            sessions.shrink_to(sessions.len().max(64));
        }
    }
}

/// Parse a `POST /online` payload: `"active <32-hex>"`, `"<32-hex>"` or `"leave <32-hex>"`.
pub fn parse_command(bytes: &[u8]) -> Result<Command, &'static str> {
    if bytes.len() > MAX_ONLINE_BODY {
        return Err("payload too large");
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid utf-8")?.trim();
    if text.is_empty() {
        return Err("empty payload");
    }
    let mut parts = text.split_ascii_whitespace();
    let first = parts.next().ok_or("empty payload")?;
    let (leave, token) = match (first, parts.next()) {
        ("active", Some(token)) => (false, token),
        ("leave", Some(token)) => (true, token),
        (token, None) => (false, token),
        _ => return Err("unexpected action"),
    };
    if parts.next().is_some() {
        return Err("unexpected trailing data");
    }
    let id = parse_session_id(token)?;
    Ok(if leave { Command::Leave(id) } else { Command::Active(id) })
}

fn parse_session_id(token: &str) -> Result<u128, &'static str> {
    if token.len() != 32 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid session id");
    }
    let id = u128::from_str_radix(token, 16).map_err(|_| "invalid session id")?;
    if id == 0 {
        return Err("invalid session id");
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID_A: &str = "0123456789abcdef0123456789abcdef";
    const ID_B: &str = "fedcba9876543210fedcba9876543210";
    const ID_C: &str = "11111111222222223333333344444444";

    #[test]
    fn command_parser_accepts_only_valid_128_bit_hex_tokens() {
        let a = u128::from_str_radix(ID_A, 16).unwrap();
        assert_eq!(parse_command(format!("active {ID_A}").as_bytes()), Ok(Command::Active(a)));
        assert_eq!(parse_command(format!("  {ID_A}\n").as_bytes()), Ok(Command::Active(a)));
        assert_eq!(parse_command(format!("leave {ID_A}").as_bytes()), Ok(Command::Leave(a)));

        assert!(parse_command(b"").is_err());
        assert!(parse_command(b"active short").is_err());
        assert!(parse_command(b"active 00000000000000000000000000000000").is_err());
        assert!(parse_command(b"active 0123456789abcdef0123456789abcdeg").is_err());
        assert!(parse_command(format!("unknown {ID_A}").as_bytes()).is_err());
        assert!(parse_command(format!("active {ID_A} extra").as_bytes()).is_err());
        assert!(parse_command(&[b'a'; MAX_ONLINE_BODY + 1]).is_err());
    }

    #[test]
    fn heartbeats_refresh_expiry_and_leave_decrements_immediately() {
        let tracker = OnlineTracker::with_limits(4, 16, Duration::from_secs(60));
        let ip: IpAddr = "198.51.100.10".parse().unwrap();
        let a = u128::from_str_radix(ID_A, 16).unwrap();
        let b = u128::from_str_radix(ID_B, 16).unwrap();
        let t0 = Instant::now();

        assert_eq!(tracker.count(t0), 0);
        assert_eq!(tracker.heartbeat(a, ip, t0), Ok(1));
        // Repeating the same tab id refreshes rather than double-counting.
        assert_eq!(tracker.heartbeat(a, ip, t0 + Duration::from_secs(20)), Ok(1));
        assert_eq!(tracker.heartbeat(b, ip, t0 + Duration::from_secs(20)), Ok(2));

        // Tab A refreshed at +20s, so at +65s both are still alive (expires at +80s).
        assert_eq!(tracker.count(t0 + Duration::from_secs(65)), 2);

        // Tab B leaves explicitly.
        assert_eq!(tracker.leave(b, t0 + Duration::from_secs(66)), 1);
        assert_eq!(tracker.count(t0 + Duration::from_secs(66)), 1);

        // Tab A expires after +80s without further heartbeats.
        assert_eq!(tracker.count(t0 + Duration::from_secs(81)), 0);
    }

    #[test]
    fn per_ip_and_global_limits_bound_the_tracker() {
        let tracker = OnlineTracker::with_limits(2, 3, Duration::from_secs(60));
        let ip1: IpAddr = "198.51.100.1".parse().unwrap();
        let ip2: IpAddr = "198.51.100.2".parse().unwrap();
        let a = u128::from_str_radix(ID_A, 16).unwrap();
        let b = u128::from_str_radix(ID_B, 16).unwrap();
        let c = u128::from_str_radix(ID_C, 16).unwrap();
        let d = 0x9999_u128;
        let now = Instant::now();

        assert_eq!(tracker.heartbeat(a, ip1, now), Ok(1));
        assert_eq!(tracker.heartbeat(b, ip1, now), Ok(2));
        assert_eq!(tracker.heartbeat(c, ip1, now), Err(Reject::PerIpLimit));

        // Another IP has its own quota until the global ceiling is reached.
        assert_eq!(tracker.heartbeat(c, ip2, now), Ok(3));
        assert_eq!(tracker.heartbeat(d, ip2, now), Err(Reject::GlobalLimit));
    }
}
