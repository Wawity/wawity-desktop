use std::io::{Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

const PROBE_WORKERS: usize = 16;
const DNS_TIMEOUT: Duration = Duration::from_secs(3);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const TLS_TIMEOUT: Duration = Duration::from_millis(3500);
const DIRECT_DNS_SERVERS: &[&str] = &["1.1.1.1", "8.8.8.8", "9.9.9.9"];

pub const BLOCK_CANDIDATES: &[(&str, &str, &str)] = &[
    ("youtube.com", "YouTube", "media"),
    ("googlevideo.com", "YouTube CDN", "media"),
    ("netflix.com", "Netflix", "media"),
    ("spotify.com", "Spotify", "media"),
    ("twitch.tv", "Twitch", "media"),
    ("soundcloud.com", "SoundCloud", "media"),
    ("vimeo.com", "Vimeo", "media"),
    ("rutracker.org", "RuTracker", "media"),
    ("discord.com", "Discord", "messaging"),
    ("gateway.discord.gg", "Discord Gateway", "messaging"),
    ("telegram.org", "Telegram", "messaging"),
    ("web.telegram.org", "Telegram Web", "messaging"),
    ("signal.org", "Signal", "messaging"),
    ("whatsapp.com", "WhatsApp", "messaging"),
    ("viber.com", "Viber", "messaging"),
    ("instagram.com", "Instagram", "social"),
    ("facebook.com", "Facebook", "social"),
    ("x.com", "X", "social"),
    ("twitter.com", "Twitter", "social"),
    ("linkedin.com", "LinkedIn", "social"),
    ("reddit.com", "Reddit", "social"),
    ("tiktok.com", "TikTok", "social"),
    ("pinterest.com", "Pinterest", "social"),
    ("chatgpt.com", "ChatGPT", "ai"),
    ("openai.com", "OpenAI", "ai"),
    ("claude.ai", "Claude", "ai"),
    ("gemini.google.com", "Gemini", "ai"),
    ("perplexity.ai", "Perplexity", "ai"),
    ("huggingface.co", "Hugging Face", "ai"),
    ("github.com", "GitHub", "dev"),
    ("gitlab.com", "GitLab", "dev"),
    ("npmjs.com", "npm", "dev"),
    ("crates.io", "crates.io", "dev"),
    ("docker.com", "Docker Hub", "dev"),
    ("stackoverflow.com", "Stack Overflow", "dev"),
    ("steamcommunity.com", "Steam Community", "gaming"),
    ("epicgames.com", "Epic Games", "gaming"),
    ("riotgames.com", "Riot Games", "gaming"),
    ("battle.net", "Battle.net", "gaming"),
    ("proton.me", "Proton", "privacy"),
    ("torproject.org", "Tor Project", "privacy"),
    ("mullvad.net", "Mullvad", "privacy"),
    ("cloudflare.com", "Cloudflare", "infra"),
    ("medium.com", "Medium", "infra"),
    ("patreon.com", "Patreon", "infra"),
    ("speakerdeck.com", "Speaker Deck", "infra"),
];

const SINKHOLE_V4: &[[u8; 4]] = &[
    [0, 0, 0, 0],
    [127, 0, 0, 1],
    [10, 10, 10, 10],
    [192, 168, 0, 1],
    [62, 33, 33, 33],
    [62, 33, 33, 34],
    [95, 213, 155, 202],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Reachable,
    DnsPoisoned,
    Unresolved,
    Refused,
    Unreachable,
    SniReset,
    SniTimeout,
}

impl Verdict {
    pub fn is_blocked(self) -> bool {
        !matches!(self, Verdict::Reachable | Verdict::Unresolved)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockReport {
    pub domain: String,
    pub label: String,
    pub category: String,
    pub blocked: bool,
    pub verdict: Verdict,
    pub elapsed_ms: u64,
}

fn weak_random(seed: u64) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    for chunk in out.chunks_mut(8) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let bytes = state.to_le_bytes();
        chunk.copy_from_slice(&bytes[..chunk.len()]);
    }
    out
}

fn push_ext(buf: &mut Vec<u8>, kind: u16, body: &[u8]) {
    buf.extend_from_slice(&kind.to_be_bytes());
    buf.extend_from_slice(&(body.len() as u16).to_be_bytes());
    buf.extend_from_slice(body);
}

fn client_hello(sni: &str, seed: u64) -> Vec<u8> {
    let mut exts = Vec::with_capacity(256);

    let host = sni.as_bytes();
    let mut name = Vec::with_capacity(host.len() + 5);
    name.extend_from_slice(&((host.len() + 3) as u16).to_be_bytes());
    name.push(0);
    name.extend_from_slice(&(host.len() as u16).to_be_bytes());
    name.extend_from_slice(host);
    push_ext(&mut exts, 0x0000, &name);

    push_ext(&mut exts, 0x000b, &[0x01, 0x00]);
    push_ext(
        &mut exts,
        0x000a,
        &[0x00, 0x08, 0x00, 0x1d, 0x00, 0x17, 0x00, 0x18, 0x00, 0x19],
    );
    push_ext(&mut exts, 0x0017, &[]);
    push_ext(&mut exts, 0xff01, &[0x00]);
    push_ext(
        &mut exts,
        0x000d,
        &[
            0x00, 0x0c, 0x04, 0x03, 0x08, 0x04, 0x04, 0x01, 0x05, 0x03, 0x08, 0x05, 0x05, 0x01,
        ],
    );
    push_ext(&mut exts, 0x002b, &[0x04, 0x03, 0x04, 0x03, 0x03]);

    let mut body = Vec::with_capacity(exts.len() + 128);
    body.extend_from_slice(&[0x03, 0x03]);
    body.extend_from_slice(&weak_random(seed));
    body.push(32);
    body.extend_from_slice(&weak_random(seed.rotate_left(21)));
    let suites: [u16; 6] = [0x1301, 0x1302, 0x1303, 0xc02b, 0xc02f, 0xc030];
    body.extend_from_slice(&((suites.len() * 2) as u16).to_be_bytes());
    for suite in suites {
        body.extend_from_slice(&suite.to_be_bytes());
    }
    body.extend_from_slice(&[0x01, 0x00]);
    body.extend_from_slice(&(exts.len() as u16).to_be_bytes());
    body.extend_from_slice(&exts);

    let mut handshake = Vec::with_capacity(body.len() + 9);
    handshake.push(0x01);
    let len = body.len();
    handshake.push((len >> 16) as u8);
    handshake.push((len >> 8) as u8);
    handshake.push(len as u8);
    handshake.extend_from_slice(&body);

    let mut record = Vec::with_capacity(handshake.len() + 5);
    record.extend_from_slice(&[0x16, 0x03, 0x01]);
    record.extend_from_slice(&(handshake.len() as u16).to_be_bytes());
    record.extend_from_slice(&handshake);
    record
}

fn is_sinkhole(addr: &SocketAddr) -> bool {
    match addr.ip() {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            if v4.is_loopback() || v4.is_unspecified() || v4.is_broadcast() {
                return true;
            }
            SINKHOLE_V4.iter().any(|known| *known == octets)
        }
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
    }
}

#[derive(Clone, Debug, Default)]
struct DirectProbe {
    bind_ip: Option<std::net::Ipv4Addr>,
    dns_servers: Vec<std::net::Ipv4Addr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DnsFailure {
    Unresolved,
    Poisoned,
}

fn direct_probe() -> DirectProbe {
    let bind_ip = crate::network::netinfo::physical_interface_ipv4();
    let mut dns_servers = crate::util::get_default_physical_interface()
        .map(|alias| crate::network::netinfo::physical_dns_servers(&alias))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|server| server.parse().ok())
        .collect::<Vec<std::net::Ipv4Addr>>();

    for server in DIRECT_DNS_SERVERS.iter().filter_map(|raw| raw.parse().ok()) {
        if !dns_servers.contains(&server) {
            dns_servers.push(server);
        }
    }

    DirectProbe { bind_ip, dns_servers }
}

fn encode_dns_name(domain: &str, out: &mut Vec<u8>) -> Result<(), ()> {
    for label in domain.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(());
        }
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    Ok(())
}

fn skip_dns_name(packet: &[u8], mut offset: usize) -> Option<usize> {
    loop {
        let len = *packet.get(offset)?;
        if len == 0 {
            return Some(offset + 1);
        }
        if len & 0xc0 == 0xc0 {
            return (offset + 2 <= packet.len()).then_some(offset + 2);
        }
        if len & 0xc0 != 0 || len > 63 {
            return None;
        }
        offset = offset.checked_add(len as usize + 1)?;
        if offset > packet.len() {
            return None;
        }
    }
}

fn query_direct_dns(
    server: std::net::Ipv4Addr,
    bind_ip: std::net::Ipv4Addr,
    domain: &str,
    id: u16,
) -> Result<Option<Vec<SocketAddr>>, ()> {
    let socket = UdpSocket::bind(SocketAddr::from((bind_ip, 0))).map_err(|_| ())?;
    socket
        .set_read_timeout(Some(DNS_TIMEOUT))
        .map_err(|_| ())?;
    socket
        .set_write_timeout(Some(DNS_TIMEOUT))
        .map_err(|_| ())?;

    let mut query = Vec::with_capacity(64);
    query.extend_from_slice(&id.to_be_bytes());
    query.extend_from_slice(&[0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    encode_dns_name(domain, &mut query)?;
    query.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]);
    socket
        .send_to(&query, SocketAddr::from((server, 53)))
        .map_err(|_| ())?;

    let mut response = [0u8; 4096];
    let (size, _) = socket.recv_from(&mut response).map_err(|_| ())?;
    let packet = &response[..size];
    if packet.len() < 12
        || u16::from_be_bytes([packet[0], packet[1]]) != id
        || packet[2] & 0x80 == 0
    {
        return Err(());
    }
    if packet[3] & 0x0f == 3 {
        return Ok(None);
    }
    if packet[3] & 0x0f != 0 {
        return Err(());
    }

    let questions = u16::from_be_bytes([packet[4], packet[5]]) as usize;
    let answers = u16::from_be_bytes([packet[6], packet[7]]) as usize;
    let mut offset = 12usize;
    for _ in 0..questions {
        offset = skip_dns_name(packet, offset).ok_or(())?;
        offset = offset.checked_add(4).ok_or(())?;
        if offset > packet.len() {
            return Err(());
        }
    }

    let mut addrs = Vec::new();
    for _ in 0..answers {
        offset = skip_dns_name(packet, offset).ok_or(())?;
        if offset.checked_add(10).ok_or(())? > packet.len() {
            return Err(());
        }
        let record_type = u16::from_be_bytes([packet[offset], packet[offset + 1]]);
        let class = u16::from_be_bytes([packet[offset + 2], packet[offset + 3]]);
        let data_len = u16::from_be_bytes([packet[offset + 8], packet[offset + 9]]) as usize;
        offset += 10;
        if offset.checked_add(data_len).ok_or(())? > packet.len() {
            return Err(());
        }
        if record_type == 1 && class == 1 && data_len == 4 {
            let ip = std::net::Ipv4Addr::new(
                packet[offset],
                packet[offset + 1],
                packet[offset + 2],
                packet[offset + 3],
            );
            addrs.push(SocketAddr::from((ip, 443)));
        }
        offset += data_len;
    }
    Ok(Some(addrs))
}

fn resolve(
    domain: &str,
    direct: &DirectProbe,
    seed: u64,
) -> Result<Vec<SocketAddr>, DnsFailure> {
    if let Some(bind_ip) = direct.bind_ip {
        let mut poisoned = false;
        for (index, server) in direct.dns_servers.iter().copied().enumerate() {
            match query_direct_dns(
                server,
                bind_ip,
                domain,
                (seed as u16).wrapping_add(index as u16),
            ) {
                Ok(Some(addrs)) if !addrs.is_empty() => return Ok(addrs),
                Ok(None) => poisoned = true,
                Err(()) => {
                }
                Ok(Some(_)) => {}
            }
        }
        return if poisoned {
            Err(DnsFailure::Poisoned)
        } else {
            Err(DnsFailure::Unresolved)
        };
    }

    let target = format!("{}:443", domain);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let found = target.to_socket_addrs().map(|it| it.collect::<Vec<_>>());
        let _ = tx.send(found);
    });
    match rx.recv_timeout(DNS_TIMEOUT) {
        Ok(Ok(addrs)) if !addrs.is_empty() => Ok(addrs),
        _ => Err(DnsFailure::Unresolved),
    }
}

fn inspect(domain: &str, seed: u64, direct: &DirectProbe) -> Verdict {
    let addrs = match resolve(domain, direct, seed) {
        Ok(list) => list,
        Err(DnsFailure::Poisoned) => return Verdict::DnsPoisoned,
        Err(DnsFailure::Unresolved) => return Verdict::Unresolved,
    };
    if addrs.iter().all(is_sinkhole) {
        return Verdict::DnsPoisoned;
    }
    let addr = match addrs.iter().find(|a| !is_sinkhole(a)) {
        Some(a) => *a,
        None => return Verdict::DnsPoisoned,
    };

    let connected = match direct.bind_ip {
        Some(bind_ip) => crate::ops::dial_bound(bind_ip, addr, CONNECT_TIMEOUT),
        None => TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).ok(),
    };
    let mut stream = match connected {
        Some(stream) => stream,
        None => {
            return Verdict::Unreachable;
        }
    };
    let _ = stream.set_nodelay(true);
    if stream.set_read_timeout(Some(TLS_TIMEOUT)).is_err()
        || stream.set_write_timeout(Some(TLS_TIMEOUT)).is_err()
    {
        return Verdict::Unreachable;
    }

    let hello = client_hello(domain, seed);
    if let Err(e) = stream.write_all(&hello) {
        let _ = stream.shutdown(Shutdown::Both);
        return match e.kind() {
            std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted => {
                Verdict::SniReset
            }
            _ => Verdict::Unreachable,
        };
    }
    let _ = stream.flush();

    let mut head = [0u8; 5];
    let outcome = stream.read(&mut head);
    let _ = stream.shutdown(Shutdown::Both);

    match outcome {
        Ok(0) => Verdict::SniReset,
        Ok(_) if head[0] == 0x16 || head[0] == 0x15 => Verdict::Reachable,
        Ok(_) => Verdict::SniReset,
        Err(e) => match e.kind() {
            std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted => {
                Verdict::SniReset
            }
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => Verdict::SniTimeout,
            _ => Verdict::Unreachable,
        },
    }
}

pub fn synthetic_hello(sni: &str, seed: u64) -> Vec<u8> {
    client_hello(sni, seed)
}

pub fn probe_tagged(domains: Vec<(String, String, String)>) -> Vec<BlockReport> {
    if domains.is_empty() {
        return Vec::new();
    }
    let base = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5bf0_3635);

    let direct = direct_probe();
    let workers = PROBE_WORKERS.min(domains.len());
    let batch = (domains.len() + workers - 1) / workers;
    let mut crew = Vec::with_capacity(workers);

    for (index, slice) in domains.chunks(batch).enumerate() {
        let part = slice.to_vec();
        let seed = base.wrapping_add((index as u64).wrapping_mul(0x1000_0001));
        let direct = direct.clone();
        crew.push(std::thread::spawn(move || {
            part.into_iter()
                .enumerate()
                .map(|(offset, (domain, label, category))| {
                    let started = std::time::Instant::now();
                    let verdict = inspect(
                        &domain,
                        seed.wrapping_add(offset as u64),
                        &direct,
                    );
                    BlockReport {
                        domain,
                        label,
                        category,
                        blocked: verdict.is_blocked(),
                        verdict,
                        elapsed_ms: started.elapsed().as_millis() as u64,
                    }
                })
                .collect::<Vec<BlockReport>>()
        }));
    }

    let mut found = Vec::with_capacity(domains.len());
    for worker in crew {
        if let Ok(part) = worker.join() {
            found.extend(part);
        }
    }
    found
}

pub fn probe(domains: Vec<(String, String)>) -> Vec<BlockReport> {
    probe_tagged(
        domains
            .into_iter()
            .map(|(domain, label)| (domain, label, "other".to_string()))
            .collect(),
    )
}

pub fn probe_defaults() -> Vec<BlockReport> {
    probe_tagged(
        BLOCK_CANDIDATES
            .iter()
            .map(|(domain, label, category)| {
                (domain.to_string(), label.to_string(), category.to_string())
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::{encode_dns_name, skip_dns_name, Verdict};

    #[test]
    fn dns_name_encoder_writes_root_terminated_labels() {
        let mut encoded = Vec::new();
        encode_dns_name("example.com", &mut encoded).unwrap();
        assert_eq!(encoded, vec![7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0]);
    }

    #[test]
    fn dns_name_parser_handles_labels_and_compression_pointers() {
        let packet = [3, b'w', b'w', b'w', 0, 0xc0, 0x00];
        assert_eq!(skip_dns_name(&packet, 0), Some(5));
        assert_eq!(skip_dns_name(&packet, 5), Some(7));
    }

    #[test]
    fn unresolved_is_not_treated_as_a_confirmed_block() {
        assert!(!Verdict::Unresolved.is_blocked());
        assert!(Verdict::DnsPoisoned.is_blocked());
        assert!(Verdict::SniReset.is_blocked());
    }
}
