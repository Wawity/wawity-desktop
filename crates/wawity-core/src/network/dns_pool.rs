use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PROBE_QUERY: Duration = Duration::from_millis(1500);
const SOFT_FAIL_MEDIAN_FACTOR: f64 = 2.5;
const BLACKLIST_AFTER: u32 = 3;
const BLACKLIST_REPROBE_EVERY: u64 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    Success,
    SoftFail,
    Blacklist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolverEntry {
    pub name: String,
    pub ip: String,
    pub tier: Tier,
    #[serde(default)]
    pub last_rtt_ms: Option<u64>,
    #[serde(default)]
    pub fail_streak: u32,
    #[serde(default)]
    pub last_probe_round: u64,
}

#[derive(Debug, Default)]
pub struct DnsPool {
    pub round: u64,
    pub entries: Vec<ResolverEntry>,
    pub best: Option<(String, String)>,
    pub last_probe_at: Option<Instant>,
}

struct DnsPoolInner {
    state: Mutex<DnsPool>,
}

static POOL: Mutex<Option<Arc<DnsPoolInner>>> = Mutex::new(None);

const POOL_DEFS: &[(&str, &str)] = &[
    ("cloudflare-1", "1.1.1.1"),
    ("cloudflare-2", "1.0.0.1"),
    ("google-1", "8.8.8.8"),
    ("google-2", "8.8.4.4"),
    ("quad9-1", "9.9.9.9"),
    ("quad9-2", "149.112.112.112"),
];

fn state_path() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    Some(dir.join("data").join("dns_pool.json"))
}

fn load_state() -> Option<DnsPool> {
    let path = state_path()?;
    let text = std::fs::read_to_string(&path).ok()?;
    let parsed: Vec<ResolverEntry> = serde_json::from_str(&text).ok()?;
    if parsed.is_empty() {
        return None;
    }
    let mut entries = parsed;
    entries.sort_by(|a, b| {
        let rank = |t: &Tier| match t {
            Tier::Success => 0u8,
            Tier::SoftFail => 1u8,
            Tier::Blacklist => 2u8,
        };
        rank(&a.tier)
            .cmp(&rank(&b.tier))
            .then_with(|| a.last_rtt_ms.unwrap_or(u64::MAX).cmp(&b.last_rtt_ms.unwrap_or(u64::MAX)))
    });
    let best = entries
        .iter()
        .find(|e| e.tier != Tier::Blacklist)
        .map(|e| (e.name.clone(), e.ip.clone()));
    Some(DnsPool {
        round: 0,
        entries,
        best,
        last_probe_at: None,
    })
}

fn save_state(state: &DnsPool) {
    let Some(path) = state_path() else { return };
    let Some(parent) = path.parent() else { return };
    let _ = std::fs::create_dir_all(parent);
    match serde_json::to_string_pretty(&state.entries) {
        Ok(json) => {
            if let Err(e) = std::fs::write(&path, json) {
                crate::util::net_debug_log(&format!("dns pool: state write failed: {}", e));
            }
        }
        Err(e) => crate::util::net_debug_log(&format!("dns pool: state serialize failed: {}", e)),
    }
}

fn pool() -> Arc<DnsPoolInner> {
    let mut slot = POOL.lock().unwrap();
    if let Some(handle) = slot.as_ref() {
        return Arc::clone(handle);
    }
    let initial = load_state().unwrap_or_else(|| DnsPool {
        entries: POOL_DEFS
            .iter()
            .map(|(name, ip)| ResolverEntry {
                name: (*name).to_string(),
                ip: (*ip).to_string(),
                tier: Tier::Success,
                last_rtt_ms: None,
                fail_streak: 0,
                last_probe_round: 0,
            })
            .collect(),
        best: None,
        round: 0,
        last_probe_at: None,
    });
    let handle = Arc::new(DnsPoolInner {
        state: Mutex::new(initial),
    });
    slot.replace(Arc::clone(&handle));
    handle
}

fn probe_one(ip: &str) -> Result<u64, String> {
    let socket =
        std::net::UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind: {}", e))?;
    socket
        .set_nonblocking(true)
        .map_err(|e| format!("nonblocking: {}", e))?;
    let addr: std::net::SocketAddr = format!("{}:53", ip)
        .parse()
        .map_err(|e| format!("addr: {}", e))?;
    socket
        .connect(addr)
        .map_err(|e| format!("connect: {}", e))?;

    let query: [u8; 32] = [
        0x12, 0x34,
        0x01, 0x00,
        0x00, 0x01,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        3, b'w', b'w', b'w',
        6, b'g', b'o', b'o', b'g', b'l', b'e',
        3, b'c', b'o', b'm',
        0,
        0x00, 0x01,
        0x00, 0x01,
    ];
    let start = Instant::now();
    loop {
        match socket.send(&query) {
            Ok(_) => break,
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() >= PROBE_QUERY {
                    return Err("timeout".into());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(format!("send: {}", e)),
        }
    }
    let mut buf = [0u8; 512];
    loop {
        match socket.recv(&mut buf) {
            Ok(n) if n > 0 => {
                if parse_dns_answer(&buf[..n]) {
                    return Ok(start.elapsed().as_millis() as u64);
                }
                return Err("bad answer".into());
            }
            Ok(_) => return Err("empty answer".into()),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() >= PROBE_QUERY {
                    return Err("timeout".into());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(format!("recv: {}", e)),
        }
    }
}

fn parse_dns_answer(buf: &[u8]) -> bool {
    if buf.len() < 12 {
        return false;
    }
    let qr = (buf[2] >> 7) & 1;
    if qr == 0 {
        return false;
    }
    let ancount = u16::from_be_bytes([buf[6], buf[7]]);
    ancount > 0
}

pub fn probe_round() -> usize {
    let handle = pool();
    let mut state = handle.state.lock().unwrap();
    probe_round_locked(&mut state)
}

fn probe_round_locked(state: &mut DnsPool) -> usize {
    state.round += 1;
    state.last_probe_at = Some(Instant::now());
    let round = state.round;

    let live: Vec<usize> = state
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            if e.tier != Tier::Blacklist {
                return true;
            }
            round.saturating_sub(e.last_probe_round) >= BLACKLIST_REPROBE_EVERY
        })
        .map(|(i, _)| i)
        .collect();
    if live.is_empty() {
        return 0;
    }

    let results_map: Arc<Mutex<HashMap<usize, Result<u64, String>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    std::thread::scope(|scope| {
        for idx in live.iter() {
            let ip = state.entries[*idx].ip.clone();
            let results_map = Arc::clone(&results_map);
            scope.spawn(move || {
                let r = probe_one(&ip);
                results_map.lock().unwrap().insert(*idx, r);
            });
        }
    });
    let results: HashMap<usize, Result<u64, String>> =
        results_map.lock().unwrap().clone();

    let mut rtts: Vec<u64> = Vec::new();
    let mut answered = 0usize;
    for (idx, res) in &results {
        state.entries[*idx].last_probe_round = round;
        match res {
            Ok(ms) => {
                rtts.push(*ms);
                answered += 1;
                let entry = &mut state.entries[*idx];
                entry.fail_streak = 0;
                entry.last_rtt_ms = Some(*ms);
                entry.tier = Tier::Success;
            }
            Err(e) => {
                let entry = &mut state.entries[*idx];
                entry.fail_streak += 1;
                if entry.fail_streak >= BLACKLIST_AFTER {
                    entry.tier = Tier::Blacklist;
                }
                crate::util::net_debug_log(&format!(
                    "dns pool: {} failed ({}): streak {}",
                    entry.name, e, entry.fail_streak
                ));
            }
        }
    }
    if rtts.len() >= 2 {
        rtts.sort_unstable();
        let median = rtts[rtts.len() / 2] as f64;
        let threshold = median * SOFT_FAIL_MEDIAN_FACTOR;
        for (idx, res) in &results {
            if let Ok(ms) = res {
                if *ms as f64 > threshold {
                    let entry = &mut state.entries[*idx];
                    if entry.tier == Tier::Success {
                        entry.tier = Tier::SoftFail;
                        crate::util::net_debug_log(&format!(
                            "dns pool: {} demoted to softfail ({} ms, median {} ms)",
                            entry.name, ms, median
                        ));
                    }
                }
            }
        }
    }
    let candidates: Vec<&ResolverEntry> = state
        .entries
        .iter()
        .filter(|e| e.tier != Tier::Blacklist && e.last_rtt_ms.is_some())
        .collect();
    if !candidates.is_empty() {
        let mut best = candidates[0];
        for c in candidates.iter().skip(1) {
            let b_ok = matches!(best.tier, Tier::Success);
            let c_ok = matches!(c.tier, Tier::Success);
            if !b_ok && c_ok
                || (b_ok == c_ok
                    && c.last_rtt_ms.unwrap_or(u64::MAX) < best.last_rtt_ms.unwrap_or(u64::MAX))
            {
                best = c;
            }
        }
        state.best = Some((best.name.clone(), best.ip.clone()));
    }
    save_state(state);
    crate::util::net_debug_log(&format!(
        "dns pool: round {} done, {}/{} answered, best = {}",
        round,
        answered,
        live.len(),
        state
            .best
            .as_ref()
            .map(|(n, _)| n.as_str())
            .unwrap_or("none (legacy path)")
    ));
    answered
}

pub fn start_probe_async() {
    let _ = std::thread::Builder::new()
        .name("dns-pool-probe".into())
        .spawn(probe_round);
}

pub fn probe_now() -> usize {
    probe_round()
}

pub fn best() -> Option<(String, String)> {
    pool().state.lock().unwrap().best.clone()
}

pub fn status() -> Vec<ResolverEntry> {
    pool().state.lock().unwrap().entries.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_answer_detects_response_with_answers() {
        let mut buf = [0u8; 12];
        buf[2] |= 0x80;
        buf[6..8].copy_from_slice(&1u16.to_be_bytes());
        assert!(parse_dns_answer(&buf));
    }

    #[test]
    fn parse_answer_rejects_question_or_empty() {
        let buf = [0u8; 12];
        assert!(!parse_dns_answer(&buf));
        assert!(!parse_dns_answer(&[]));
        assert!(!parse_dns_answer(&[0, 0, 0x80, 0]));
    }

    #[test]
    fn pool_defs_are_well_formed_ipv4() {
        for (name, ip) in POOL_DEFS {
            assert!(!name.is_empty());
            assert!(
                ip.parse::<std::net::Ipv4Addr>().is_ok(),
                "{} is not IPv4",
                ip
            );
        }
    }

    #[test]
    fn query_wire_format_is_32_bytes() {
        let q: [u8; 32] = [
            0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 3, b'w', b'w',
            b'w', 6, b'g', b'o', b'o', b'g', b'l', b'e', 3, b'c', b'o', b'm', 0, 0x00, 0x01, 0x00,
            0x01,
        ];
        assert_eq!(q.len(), 32);
    }
}
