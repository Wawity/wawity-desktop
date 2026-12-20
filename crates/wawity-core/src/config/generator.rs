use crate::config::parser::{
    Hysteria2Params, ProxyConfig, ShadowsocksParams, TrojanParams, TuicParams, VlessParams,
    VmessParams,
};
use crate::constants::LOCAL_PROXY_PORT;
use crate::error::VpnError;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

thread_local! {
    
    static MAIN_SELECTOR_MEMBERS: std::cell::RefCell<Option<Vec<ProxyConfig>>> =
        const { std::cell::RefCell::new(None) };
}

pub const MAIN_SELECTOR_TAG: &str = "wawity-main";

pub const CLASH_API_PORT: u16 = 9097;
use zeroize::Zeroize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitMode {
    Off,
    Exclude,
    Include,
    Smart,
}

impl SplitMode {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "include" | "only" | "allowlist" => SplitMode::Include,
            "smart" | "auto" | "blocked" => SplitMode::Smart,
            "off" | "disabled" | "none" => SplitMode::Off,
            _ => SplitMode::Exclude,
        }
    }

    pub fn is_include(self) -> bool {
        matches!(self, SplitMode::Include | SplitMode::Smart)
    }
}

fn tunnel_rest_for_split(mode: SplitMode, route_all: bool, kill_switch: bool) -> bool {
    !mode.is_include() && (route_all || kill_switch)
}

#[derive(Debug, Clone, Default)]
pub struct SplitConfig {
    pub apps: Vec<String>,
    pub processes: Vec<String>,
    pub domains: Vec<String>,
    pub ips: Vec<String>,
    pub mode: Option<SplitMode>,
}

impl SplitConfig {
    pub fn exclude(apps: Vec<String>) -> Self {
        Self { apps, processes: Vec::new(), domains: Vec::new(), ips: Vec::new(), mode: Some(SplitMode::Exclude) }
    }

    pub fn resolved_mode(&self) -> SplitMode {
        self.mode.unwrap_or_else(|| {
            if self.is_empty() {
                SplitMode::Off
            } else {
                SplitMode::Exclude
            }
        })
    }

    pub fn is_empty(&self) -> bool {
        self.apps.is_empty()
            && self.processes.is_empty()
            && self.domains.is_empty()
            && self.ips.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DpiProfile {
    Off,
    Soft,
    Medium,
    Hard,
}

impl DpiProfile {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "soft" | "light" | "low" => DpiProfile::Soft,
            "medium" | "mid" | "balanced" => DpiProfile::Medium,
            "hard" | "strong" | "max" | "aggressive" => DpiProfile::Hard,
            _ => DpiProfile::Off,
        }
    }

    pub fn packet_fragment(self) -> bool {
        !matches!(self, DpiProfile::Off)
    }

    pub fn record_fragment(self) -> bool {
        matches!(self, DpiProfile::Medium | DpiProfile::Hard)
    }

    pub fn fallback_delay(self) -> &'static str {
        match self {
            DpiProfile::Soft => "300ms",
            DpiProfile::Medium => "500ms",
            DpiProfile::Hard => "800ms",
            DpiProfile::Off => "",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct RouteRuleSpec {
    #[serde(default)]
    pub domain: Vec<String>,
    #[serde(default)]
    pub domain_suffix: Vec<String>,
    #[serde(default)]
    pub domain_keyword: Vec<String>,
    #[serde(default)]
    pub ip_cidr: Vec<String>,
    #[serde(default)]
    pub process_name: Vec<String>,
    #[serde(default)]
    pub action: String,
}

pub struct ConfigGenerator {
    pub kill_switch: bool,
    pub block_ads: bool,
    pub bypass_apps: Vec<String>,
    pub split_processes: Vec<String>,
    pub split_domains: Vec<String>,
    pub split_ips: Vec<String>,
    pub split_mode: SplitMode,
    pub tun_interface: String,
    pub tun_mtu: u32,
    pub quantum_resistant: bool,
    pub binary_path: String,
    pub app_exe_path: String,
    pub ads_ruleset_path: Option<String>,
    pub private_ruleset_path: Option<String>,
    pub default_interface: Option<String>,
    pub strict_route: bool,
    pub allow_insecure: bool,
    pub tunnel_own_traffic: bool,
    pub bootstrap_ip: String,
    pub bootstrap_ip_alt: String,
    pub system_dns: Option<String>,
    pub dpi_profile: DpiProfile,
    pub route_rules: Vec<RouteRuleSpec>,
    pub route_all: bool,
    pub dns_remote: String,
    pub dns_custom_doh: Option<String>,
    pub dns_block_lists: bool,
    
    pub main_selector: Option<crate::engine::SelectorOptions>,
}

impl ConfigGenerator {
    pub fn new(
        kill_switch: bool,
        split: SplitConfig,
        quantum_resistant: bool,
        binary_path: String,
        app_exe_path: String,
    ) -> Self {
        let split_mode = split.resolved_mode();
        let normalized_bypass = crate::util::normalize_path_list(&split.apps);
        Self {
            kill_switch,
            block_ads: true,
            bypass_apps: normalized_bypass,
            split_processes: Self::clean_list(&split.processes),
            split_domains: Self::clean_list(&split.domains),
            split_ips: Self::clean_list(&split.ips),
            split_mode,
            tun_interface: "wawity-tun0".to_string(),
            tun_mtu: 1400,
            quantum_resistant,
            binary_path: crate::util::normalize_windows_path(&binary_path),
            app_exe_path: crate::util::normalize_windows_path(&app_exe_path),
            ads_ruleset_path: None,
            private_ruleset_path: None,
            default_interface: None,
            strict_route: true,
            allow_insecure: false,
            tunnel_own_traffic: true,
            bootstrap_ip: "1.1.1.1".to_string(),
            bootstrap_ip_alt: "1.0.0.1".to_string(),
            system_dns: None,
            dpi_profile: DpiProfile::Off,
            route_rules: Vec::new(),
            route_all: true,
            dns_remote: "cloudflare".to_string(),
            dns_custom_doh: None,
            dns_block_lists: true,
            main_selector: None,
        }
    }

    pub fn with_ad_blocking(mut self, enabled: bool) -> Self {
        self.block_ads = enabled;
        self
    }

    pub fn with_routing(mut self, rules: Vec<RouteRuleSpec>, route_all: bool) -> Self {
        self.route_rules = rules;
        self.route_all = route_all;
        self
    }

    pub fn with_local_rulesets(
        mut self,
        ads_path: Option<PathBuf>,
        private_path: Option<PathBuf>,
    ) -> Self {
        self.ads_ruleset_path = ads_path
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        self.private_ruleset_path = private_path
            .filter(|p| p.exists())
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        self
    }

    pub fn with_default_interface(mut self, iface: Option<String>) -> Self {
        self.default_interface = iface.filter(|s| !s.is_empty());
        self
    }

    pub fn with_dpi(mut self, raw: &str) -> Self {
        self.dpi_profile = DpiProfile::parse(raw);
        self
    }

    pub fn with_privacy(
        mut self,
        strict_route: bool,
        allow_insecure: bool,
        tunnel_own_traffic: bool,
        bootstrap: &str,
    ) -> Self {
        self.strict_route = strict_route;
        self.allow_insecure = allow_insecure;
        self.tunnel_own_traffic = tunnel_own_traffic;
        let (a, b) = match bootstrap {
            "google" => ("8.8.8.8", "8.8.4.4"),
            "quad9" => ("9.9.9.9", "149.112.112.112"),
            "mullvad" => ("194.242.2.2", "193.19.108.2"),
            "dns_sbi" => ("185.222.222.222", "45.11.45.121"),
            "dns_sby" => ("45.90.28.0", "45.90.30.0"),
            "digitale" => ("185.95.218.42", "185.95.218.43"),
            "yandex" => ("77.88.8.8", "77.88.8.1"),
            _ => ("1.1.1.1", "1.0.0.1"),
        };
        self.bootstrap_ip = a.to_string();
        self.bootstrap_ip_alt = b.to_string();
        self
    }

    pub fn with_system_dns(mut self, server: Option<String>) -> Self {
        self.system_dns = server;
        self
    }

    
    pub fn with_dns_center(
        mut self,
        remote: &str,
        custom_doh: Option<&str>,
        block_lists: bool,
    ) -> Self {
        self.dns_remote = match remote {
            "google" | "quad9" | "adguard" | "mullvad" | "dns_sbi" | "dns_sby" | "digitale"
            | "yandex" => remote.to_string(),
            _ => "cloudflare".to_string(),
        };
        let clean = custom_doh
            .map(|s| s.trim().to_string())
            .filter(|s| s.starts_with("https://") && !s.is_empty());
        self.dns_custom_doh = clean;
        self.dns_block_lists = block_lists;
        if let Some((name, ip)) = crate::network::dns_pool::best() {
            crate::util::net_debug_log(&format!(
                "dns center: bootstrap UDP server = {} ({}) from the live pool",
                name, ip
            ));
            self.bootstrap_ip = ip;
        }
        self
    }

    
    
    pub fn with_main_selector(mut self, opts: crate::engine::SelectorOptions) -> Self {
        if opts.is_empty() {
            self.main_selector = None;
            return self;
        }
        let mut members: Vec<ProxyConfig> = Vec::new();
        for url in &opts.urls {
            if let Ok(cfg) = crate::config::parser::parse_subscription(url) {
                members.push(cfg);
            }
        }
        if members.len() < 2 {
            
            self.main_selector = None;
            return self;
        }
        self.main_selector = Some(crate::engine::SelectorOptions {
            strategy: if opts.strategy == "urltest" { "urltest".into() } else { "select".into() },
            urls: Vec::new(),
        });
        
        MAIN_SELECTOR_MEMBERS.with(|slot| {
            *slot.borrow_mut() = Some(members);
        });
        self
    }

    fn bootstrap_resolver_tag(&self) -> &'static str {
        "direct-dns"
    }

    fn ads_enabled(&self) -> bool {
        self.block_ads && self.ads_ruleset_path.is_some()
    }

    fn private_ruleset_enabled(&self) -> bool {
        self.private_ruleset_path.is_some()
    }

    pub fn to_json(
        &self,
        exit: &ProxyConfig,
        entry: Option<&ProxyConfig>,
    ) -> Result<String, VpnError> {
        let cfg = self.build(exit, entry)?;
        serde_json::to_string_pretty(&cfg).map_err(|e| VpnError::JsonError(e.to_string()))
    }

    fn build(
        &self,
        exit: &ProxyConfig,
        entry: Option<&ProxyConfig>,
    ) -> Result<Value, VpnError> {
        let mut outbounds: Vec<Value> = Vec::new();

        let fanout_members = {
            let selector_active =
                MAIN_SELECTOR_MEMBERS.with(|slot| slot.borrow().is_some());
            if entry.is_none() && !selector_active {
                self.build_fanout_outbounds(&mut outbounds, exit)?
            } else {
                Vec::new()
            }
        };

        if let Some(entry_cfg) = entry {
            outbounds.push(self.build_proxy_outbound(entry_cfg, "proxy-entry", None)?);
            outbounds.push(self.build_proxy_outbound(exit, "proxy", Some("proxy-entry"))?);
        } else if fanout_members.is_empty() {
            outbounds.push(self.build_proxy_outbound(exit, "proxy", None)?);
        }

        outbounds.push(self.build_direct_outbound());

        
        let mut group_tag: Option<String> = None;
        let selector_members =
            MAIN_SELECTOR_MEMBERS.with(|slot| slot.borrow().clone());
        if let Some(members) = selector_members {
            let mut tags: Vec<String> = vec!["proxy".to_string()];
            for (i, member) in members.iter().enumerate() {
                let tag = format!("sel-{}", i);
                outbounds.push(
                    self.build_proxy_outbound(member, &tag, None)?,
                );
                tags.push(tag);
            }
            let mut group = if self
                .main_selector
                .as_ref()
                .map(|s| s.strategy == "urltest")
                .unwrap_or(false)
            {
                json!({
                    "type": "urltest",
                    "tag": MAIN_SELECTOR_TAG,
                    "outbounds": tags,
                    "url": "https://www.gstatic.com/generate_204",
                    "interval": "5m",
                    "tolerance": 60
                })
            } else {
                json!({
                    "type": "selector",
                    "tag": MAIN_SELECTOR_TAG,
                    "outbounds": tags,
                    "default": "proxy",
                    "interrupt_exist_connections": true
                })
            };
            if self.default_interface.is_some() && false {
                
                let _ = &mut group;
            }
            outbounds.push(group);
            group_tag = Some(MAIN_SELECTOR_TAG.to_string());
        }

        if !fanout_members.is_empty() {
            outbounds.push(json!({
                "type": "urltest",
                "tag": "proxy",
                "outbounds": fanout_members,
                "url": "https://www.gstatic.com/generate_204",
                "interval": "30s",
                "tolerance": 50,
                "idle_timeout": "60s"
            }));
        }

        let log_file = std::env::temp_dir().join("wawity.log");
        crate::util::rotate_log_if_oversized(&log_file);
        let log_path = log_file.to_string_lossy().replace('\\', "/");

        let mut cfg = json!({
            "log": {
                "disabled": false,
                "level": "info",
                "output": log_path,
                "timestamp": true
            },
            "dns": self.build_dns(),
            "inbounds": [
                self.build_tun_inbound(),
                self.build_mixed_inbound()
            ],
            "outbounds": outbounds,
            "route": self.build_route_tuned()
        });

        if let Some(tag) = group_tag {
            cfg["route"]["final"] = json!(tag);
            cfg["experimental"] = json!({
                "clash_api": {
                    "external_controller": format!("127.0.0.1:{}", CLASH_API_PORT),
                    "default_mode": "rule"
                }
            });
        }

        let rule_sets = self.build_rule_sets();
        if !rule_sets.is_empty() {
            cfg["route"]["rule_set"] = json!(rule_sets);
        }

        MAIN_SELECTOR_MEMBERS.with(|slot| *slot.borrow_mut() = None);

        Ok(cfg)
    }

    fn build_direct_outbound(&self) -> Value {
        let mut direct = json!({
            "type": "direct",
            "tag": "direct"
        });
        if let Some(iface) = &self.default_interface {
            direct["bind_interface"] = json!(iface);
        }
        direct
    }

    const VALVE_GAME_RANGES: [&'static str; 10] = [
        "155.133.0.0/16",
        "162.254.192.0/21",
        "146.66.152.0/21",
        "185.25.180.0/22",
        "205.196.6.0/24",
        "103.10.124.0/23",
        "103.28.54.0/24",
        "208.64.200.0/22",
        "192.69.96.0/22",
        "45.121.184.0/23"
    ];

    fn build_tun_inbound(&self) -> Value {
        let mtu = self.tun_mtu;
        let mut tun = json!({
            "type": "tun",
            "tag": "tun-in",
            "interface_name": self.tun_interface,
            "address": [
                "172.19.0.1/30",
                "fdfe:dcba:9876::1/126"
            ],
            "mtu": mtu,
            "auto_route": true,
            "strict_route": self.strict_route,
            "stack": "mixed"
        });
        if !self.kill_switch
            && self.split_mode == SplitMode::Exclude
            && !self.bypass_apps.is_empty()
        {
            tun["route_exclude_address"] = json!(Self::VALVE_GAME_RANGES);
            crate::util::net_debug_log(&format!(
                "tun exclude: {} valve ranges kernel-bypassed",
                Self::VALVE_GAME_RANGES.len()
            ));
        }
        tun
    }

    fn build_mixed_inbound(&self) -> Value {
        json!({
            "type": "mixed",
            "tag": "mixed-in",
            "listen": "127.0.0.1",
            "listen_port": LOCAL_PROXY_PORT
        })
    }

    fn build_dns(&self) -> Value {
        let mut rules: Vec<Value> = Vec::new();

        rules.push(json!({
            "query_type": ["AAAA"],
            "action": "predefined",
            "rcode": "NOERROR"
        }));

        
        
        if self.ads_enabled() && self.dns_block_lists {
            rules.push(json!({
                "rule_set": ["geosite-category-ads-all"],
                "action": "reject"
            }));
        }

        let split_dns_server = if self.split_mode.is_include() {
            "remote-dns-doh"
        } else if self.system_dns.is_some() {
            "isp-dns"
        } else {
            "direct-dns"
        };
        if self.split_mode != SplitMode::Off {
            if !self.bypass_apps.is_empty() {
                rules.push(json!({
                    "process_path": self.bypass_apps,
                    "server": split_dns_server
                }));
            }
            let bypass_names = self.all_process_names();
            if !bypass_names.is_empty() {
                rules.push(json!({
                    "process_name": bypass_names,
                    "server": split_dns_server
                }));
            }
            if !self.split_domains.is_empty() {
                rules.push(json!({
                    "domain_suffix": self.split_domains,
                    "server": split_dns_server
                }));
            }
        }

        let (remote_a, remote_b, doh_port, tls_port): (&str, &str, u16, u16) =
            match self.dns_remote.as_str() {
                "google" => ("8.8.8.8", "8.8.4.4", 443, 853),
                "quad9" => ("9.9.9.9", "149.112.112.112", 443, 853),
                "adguard" => ("94.140.14.14", "94.140.15.15", 443, 853),
                "mullvad" => ("194.242.2.2", "193.19.108.2", 443, 853),
                "dns_sbi" => ("185.222.222.222", "45.11.45.121", 443, 853),
                "dns_sby" => ("45.90.28.0", "45.90.30.0", 443, 853),
                "digitale" => ("185.95.218.42", "185.95.218.43", 443, 853),
                "yandex" => ("77.88.8.8", "77.88.8.1", 443, 853),
                _ => ("1.1.1.1", "1.0.0.1", 443, 853),
            };

        let mut plain_dns = json!({
            "type": "udp",
            "tag": "direct-dns",
            "server": self.bootstrap_ip,
            "server_port": 53
        });

        let mut remote_doh = json!({
            "type": "https",
            "tag": "remote-dns-doh",
            "server": remote_a,
            "server_port": doh_port,
            "detour": "proxy"
        });

        
        if let Some(custom) = &self.dns_custom_doh {
            if let Some(host) = custom
                .trim_start_matches("https://")
                .split('/')
                .next()
                .filter(|h| !h.is_empty())
            {
                let host = host.split(':').next().unwrap_or(host).to_string();
                remote_doh["server"] = json!(host);
                if host.parse::<std::net::IpAddr>().is_err() {
                    remote_doh["domain_resolver"] = json!("direct-dns");
                }
            }
        }

        if self.default_interface.is_some() {
            plain_dns["detour"] = json!("direct");
        }

        let mut servers = vec![
            remote_doh,
            json!({
                "type": "tls",
                "tag": "remote-dns",
                "server": remote_b,
                "server_port": tls_port,
                "detour": "proxy"
            }),
            plain_dns,
        ];

        if let Some(isp) = &self.system_dns {
            let mut isp_server = json!({
                "type": "udp",
                "tag": "isp-dns",
                "server": isp,
                "server_port": 53
            });
            if self.default_interface.is_some() {
                isp_server["detour"] = json!("direct");
            }
            servers.push(isp_server);
        }

        json!({
            "servers": servers,
            "rules": rules,
            "final": if self.split_mode.is_include() { "direct-dns" } else { "remote-dns-doh" },
            "strategy": "ipv4_only",
            "independent_cache": true
        })
    }

    fn build_rule_sets(&self) -> Vec<Value> {
        let mut sets = Vec::new();
        if self.ads_enabled() {
            sets.push(json!({
                "tag": "geosite-category-ads-all",
                "type": "local",
                "format": "binary",
                "path": self.ads_ruleset_path.as_ref().unwrap()
            }));
        }
        if self.private_ruleset_enabled() {
            sets.push(json!({
                "tag": "geosite-private",
                "type": "local",
                "format": "binary",
                "path": self.private_ruleset_path.as_ref().unwrap()
            }));
        }
        sets
    }

    fn clean_list(items: &[String]) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for item in items {
            let trimmed = item.trim().trim_start_matches("*.").to_ascii_lowercase();
            if trimmed.is_empty() {
                continue;
            }
            if seen.insert(trimmed.clone()) {
                out.push(trimmed);
            }
        }
        out
    }

    fn split_cidrs(&self) -> Vec<String> {
        self.split_ips
            .iter()
            .map(|raw| if raw.contains('/') { raw.clone() } else if raw.contains(':') { format!("{}/128", raw) } else { format!("{}/32", raw) })
            .collect()
    }

    fn split_process_rules(&self, outbound: &str) -> Vec<Value> {
        let mut rules = Vec::new();
        if !self.bypass_apps.is_empty() {
            rules.push(json!({
                "process_path": self.bypass_apps,
                "outbound": outbound
            }));
        }
        let names = self.all_process_names();
        if !names.is_empty() {
            rules.push(json!({
                "process_name": names,
                "outbound": outbound
            }));
        }
        rules
    }

    fn all_process_names(&self) -> Vec<String> {
        let mut names = Self::bypass_process_names(&self.bypass_apps);
        let mut seen: std::collections::HashSet<String> = names.iter().cloned().collect();
        for raw in &self.split_processes {
            let trimmed = raw.trim().trim_matches(['\\', '/']).trim();
            if trimmed.is_empty() {
                continue;
            }
            for variant in [trimmed.to_string(), trimmed.to_lowercase()] {
                if seen.insert(variant.clone()) {
                    names.push(variant);
                }
            }
        }
        names
    }

    fn split_network_rules(&self, outbound: &str) -> Vec<Value> {
        let mut rules = Vec::new();
        if !self.split_domains.is_empty() {
            rules.push(json!({
                "domain_suffix": self.split_domains,
                "outbound": outbound
            }));
        }
        let cidrs = self.split_cidrs();
        if !cidrs.is_empty() {
            rules.push(json!({
                "ip_cidr": cidrs,
                "outbound": outbound
            }));
        }
        rules
    }

    fn bypass_process_names(paths: &[String]) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut names = Vec::new();
        for path in paths {
            let Some(raw) = path.rsplit(['\\', '/']).next() else { continue };
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            for variant in [trimmed.to_string(), trimmed.to_lowercase()] {
                if seen.insert(variant.clone()) {
                    names.push(variant);
                }
            }
        }
        names
    }

    fn build_role_rules(&self) -> Vec<Value> {
        let mut out: Vec<Value> = Vec::new();
        for spec in &self.route_rules {
            let mut rule = serde_json::Map::new();
            let mut matched = false;
            if !spec.domain.is_empty() {
                rule.insert("domain".to_string(), json!(spec.domain));
                matched = true;
            }
            if !spec.domain_suffix.is_empty() {
                rule.insert("domain_suffix".to_string(), json!(spec.domain_suffix));
                matched = true;
            }
            if !spec.domain_keyword.is_empty() {
                rule.insert("domain_keyword".to_string(), json!(spec.domain_keyword));
                matched = true;
            }
            if !spec.ip_cidr.is_empty() {
                rule.insert("ip_cidr".to_string(), json!(spec.ip_cidr));
                matched = true;
            }
            if !spec.process_name.is_empty() {
                rule.insert("process_name".to_string(), json!(spec.process_name));
                matched = true;
            }
            if !matched {
                continue;
            }
            match spec.action.as_str() {
                "block" => {
                    rule.insert("action".to_string(), json!("reject"));
                }
                "direct" => {
                    rule.insert(
                        "outbound".to_string(),
                        json!(if self.kill_switch { "proxy" } else { "direct" }),
                    );
                }
                _ => {
                    rule.insert("outbound".to_string(), json!("proxy"));
                }
            }
            out.push(Value::Object(rule));
        }
        out
    }

    fn build_route_tuned(&self) -> Value {
        let mut route = self.build_route();
        let frag = self.dpi_profile.packet_fragment();
        let record = self.dpi_profile.record_fragment();
        if !frag && !record {
            return route;
        }

        let mut rule = json!({
            "action": "route-options",
            "network": ["tcp"],
            "port": [443, 8443]
        });
        if record {
            rule["tls_record_fragment"] = json!(true);
            let delay = self.dpi_profile.fallback_delay();
            if !delay.is_empty() {
                rule["tls_fragment_fallback_delay"] = json!(delay);
            }
        } else {
            rule["tls_fragment"] = json!(true);
            let delay = self.dpi_profile.fallback_delay();
            if !delay.is_empty() {
                rule["tls_fragment_fallback_delay"] = json!(delay);
            }
        }

        match route.get_mut("rules").and_then(|r| r.as_array_mut()) {
            Some(rules) => rules.insert(0, rule),
            None => route["rules"] = json!([rule]),
        }
        route
    }

    fn build_route(&self) -> Value {
        let mut rules: Vec<Value> = Vec::new();

        let split_target = if self.split_mode.is_include() { "proxy" } else { "direct" };
        if self.split_mode == SplitMode::Off {
            crate::util::net_debug_log("split apply: disabled");
        } else {
            crate::util::net_debug_log(&format!(
                "split apply: mode {:?} target {} apps {} domains {} ips {}",
                self.split_mode,
                split_target,
                self.bypass_apps.len(),
                self.split_domains.len(),
                self.split_ips.len()
            ));
            for rule in self.split_process_rules(split_target) {
                rules.push(rule);
            }
        }

        rules.push(json!({
            "inbound": ["tun-in", "mixed-in"],
            "action": "sniff"
        }));

        rules.push(json!({
            "protocol": "dns",
            "action": "hijack-dns"
        }));

        rules.push(json!({
            "inbound": ["tun-in"],
            "ip_version": 6,
            "ip_is_private": false,
            "action": "reject"
        }));

        rules.push(json!({
            "network": "udp",
            "port": 443,
            "action": "reject"
        }));

        if self.split_mode != SplitMode::Off {
            for rule in self.split_network_rules(split_target) {
                rules.push(rule);
            }
        }

        rules.push(json!({
            "inbound": ["mixed-in"],
            "outbound": "proxy"
        }));

        let mut direct_paths = vec![self.binary_path.clone()];
        if !self.tunnel_own_traffic {
            direct_paths.push(self.app_exe_path.clone());
        }
        rules.push(json!({
            "process_path": direct_paths,
            "outbound": "direct"
        }));

        if self.ads_enabled() {
            rules.push(json!({
                "rule_set": ["geosite-category-ads-all"],
                "action": "reject"
            }));
        }

        rules.push(json!({
            "ip_is_private": true,
            "outbound": "direct"
        }));

        if self.private_ruleset_enabled() {
            rules.push(json!({
                "rule_set": ["geosite-private"],
                "outbound": "direct"
            }));
        }

        for rule in self.build_role_rules() {
            rules.push(rule);
        }

        let tunnel_rest =
            tunnel_rest_for_split(self.split_mode, self.route_all, self.kill_switch);

        let selector_on = MAIN_SELECTOR_MEMBERS.with(|s| s.borrow().is_some());
        let main_out = if selector_on { MAIN_SELECTOR_TAG } else { "proxy" };

        rules.push(json!({
            "inbound": ["mixed-in", "tun-in"],
            "outbound": if tunnel_rest { main_out } else { "direct" }
        }));

        if self.kill_switch && tunnel_rest {
            rules.push(json!({
                "network": ["tcp", "udp"],
                "action": "reject",
                "method": "drop"
            }));
        }

        let final_out = if !tunnel_rest {
            "direct"
        } else if self.kill_switch || selector_on {
            main_out
        } else {
            "direct"
        };

        let mut route = json!({
            "rules": rules,
            "final": final_out,
            "auto_detect_interface": self.default_interface.is_none(),
            "default_domain_resolver": self.bootstrap_resolver_tag(),
            "find_process": true
        });

        if let Some(iface) = &self.default_interface {
            route["default_interface"] = json!(iface);
        }

        route
    }
    fn build_proxy_outbound(
        &self,
        proxy: &ProxyConfig,
        tag: &str,
        detour: Option<&str>,
    ) -> Result<Value, VpnError> {
        let mut out = match proxy {
            ProxyConfig::Vless(p) => self.build_vless(p)?,
            ProxyConfig::Vmess(p) => self.build_vmess(p)?,
            ProxyConfig::Trojan(p) => self.build_trojan(p)?,
            ProxyConfig::Shadowsocks(p) => self.build_shadowsocks(p),
            ProxyConfig::Hysteria2(p) => self.build_hysteria2(p),
            ProxyConfig::Tuic(p) => self.build_tuic(p),
        };

        out["tag"] = json!(tag);
        out["domain_resolver"] = json!(self.bootstrap_resolver_tag());
        out["udp_fragment"] = json!(true);

        if let Some(d) = detour {
            out["detour"] = json!(d);
        }

        Ok(out)
    }

    fn build_fanout_outbounds(
        &self,
        outbounds: &mut Vec<Value>,
        proxy: &ProxyConfig,
    ) -> Result<Vec<String>, VpnError> {
        let ProxyConfig::Vless(p) = proxy else {
            return Ok(Vec::new());
        };
        if p.security != "tls" {
            return Ok(Vec::new());
        }
        let primary = Self::normalise_fingerprint(&p.fingerprint);
        let mut fps: Vec<String> = vec![primary.clone()];
        for cand in ["chrome", "firefox", "safari", "ios"] {
            if !fps.iter().any(|f| f == cand) {
                fps.push(cand.to_string());
            }
        }
        fps.truncate(3);
        if fps.len() < 2 {
            return Ok(Vec::new());
        }

        let mut tags: Vec<String> = vec!["proxy-main".to_string()];
        outbounds.push(self.build_proxy_outbound(proxy, "proxy-main", None)?);
        for (i, fp) in fps.iter().enumerate().skip(1) {
            let mut alt = p.clone();
            alt.fingerprint = fp.clone();
            let tag = format!("proxy-fp{}", i);
            outbounds.push(self.build_proxy_outbound(&ProxyConfig::Vless(alt), &tag, None)?);
            tags.push(tag);
        }
        Ok(tags)
    }

    fn pq_curves(&self) -> Value {
        json!(["X25519MLKEM768", "X25519"])
    }

    /// Map a panel's uTLS fingerprint onto one this sing-box build accepts.
    ///
    /// Panels ship vendor names (`hellofirefox_120`, `firefox_auto`, ...) that
    /// a pinned sing-box does not know, and an unknown name is a *fatal*
    /// config error there: one exotic server aborted startup with
    /// `initialize outbound[0]: unknown uTLS fingerprint` and took the whole
    /// tunnel down. Degrade to the family the name carries instead.
    fn normalise_fingerprint(raw: &str) -> String {
        const EXACT: [&str; 12] = [
            "chrome",
            "firefox",
            "edge",
            "safari",
            "360",
            "qq",
            "ios",
            "android",
            "random",
            "randomized",
            "randomizedalpn",
            "randomizednoalpn",
        ];
        let name = raw.trim().to_ascii_lowercase();
        if name.is_empty() {
            return "chrome".to_string();
        }
        if EXACT.contains(&name.as_str()) {
            return name;
        }
        if name.contains("random") {
            return "randomized".to_string();
        }
        for family in ["chrome", "firefox", "edge", "safari", "ios", "android", "360", "qq"] {
            if name.contains(family) {
                return family.to_string();
            }
        }
        "chrome".to_string()
    }

    fn build_tls_plain(&self, sni: &str, fp: &str, insecure: bool) -> Value {
        let insecure = self.effective_insecure(sni, insecure);
        if insecure {
            log::warn!(
                "TLS certificate validation relaxed (subscription flag, global setting, or IP-literal sni): {}",
                sni
            );
        }

        let mut tls = json!({
            "enabled": true,
            "server_name": sni,
            "insecure": insecure,
            "utls": {
                "enabled": !fp.trim().is_empty(),
                "fingerprint": Self::normalise_fingerprint(fp)
            }
        });

        if self.quantum_resistant {
            tls["curve_preferences"] = self.pq_curves();
        }

        tls
    }

    fn effective_insecure(&self, sni: &str, requested: bool) -> bool {
        requested || self.allow_insecure || sni.parse::<std::net::IpAddr>().is_ok()
    }

    fn build_tls_reality(&self, sni: &str, fp: &str, pubkey: &str, sid: &str) -> Value {
        json!({
            "enabled": true,
            "server_name": sni,
            "utls": {
                "enabled": true,
                "fingerprint": Self::normalise_fingerprint(fp)
            },
            "reality": {
                "enabled": true,
                "public_key": pubkey,
                "short_id": sid
            }
        })
    }

    fn build_transport(
        &self,
        network: &str,
        path: &str,
        host: &str,
        svc: &str,
        header_type: &str,
    ) -> Option<Value> {
        match network {
            "ws" => {
                let mut t = json!({
                    "type": "ws",
                    "path": if path.is_empty() { "/" } else { path }
                });
                if !host.is_empty() {
                    t["headers"] = json!({ "Host": host });
                }
                Some(t)
            }
            "grpc" => Some(json!({
                "type": "grpc",
                "service_name": svc
            })),
            "http" | "tcp" if header_type == "http" => {
                let mut t = json!({
                    "type": "http",
                    "path": if path.is_empty() { "/" } else { path }
                });
                if !host.is_empty() {
                    t["host"] = json!([host]);
                }
                Some(t)
            }
            "http" => {
                let mut t = json!({
                    "type": "http",
                    "path": if path.is_empty() { "/" } else { path }
                });
                if !host.is_empty() {
                    t["host"] = json!([host]);
                }
                Some(t)
            }
            "httpupgrade" => {
                let mut t = json!({
                    "type": "httpupgrade",
                    "path": if path.is_empty() { "/" } else { path }
                });
                if !host.is_empty() {
                    t["host"] = json!(host);
                }
                Some(t)
            }
            _ => None,
        }
    }

    fn build_vless(&self, p: &VlessParams) -> Result<Value, VpnError> {
        let mut out = json!({
            "type": "vless",
            "server": p.server,
            "server_port": p.port,
            "uuid": p.uuid,
            "packet_encoding": "xudp"
        });

        if !p.flow.is_empty() {
            out["flow"] = json!(p.flow);
        }

        out["tls"] = match p.security.as_str() {
            "reality" => self.build_tls_reality(
                &p.sni,
                &p.fingerprint,
                &p.public_key,
                &p.short_id,
            ),
            "tls" => self.build_tls_plain(&p.sni, &p.fingerprint, p.insecure),
            _ => json!({ "enabled": false }),
        };

        if let Some(t) = self.build_transport(
            &p.network,
            &p.path,
            &p.host,
            &p.service_name,
            "",
        ) {
            out["transport"] = t;
        }

        Ok(out)
    }

    fn build_vmess(&self, p: &VmessParams) -> Result<Value, VpnError> {
        let mut out = json!({
            "type": "vmess",
            "server": p.server,
            "server_port": p.port,
            "uuid": p.uuid,
            "alter_id": p.alter_id,
            "security": if p.security.is_empty() { "auto" } else { p.security.as_str() }
        });

        if p.tls {
            out["tls"] = self.build_tls_plain(&p.sni, "chrome", p.insecure);
        }

        if let Some(t) = self.build_transport(
            &p.network,
            &p.path,
            &p.host,
            &p.service_name,
            &p.header_type,
        ) {
            out["transport"] = t;
        }

        Ok(out)
    }

    fn build_trojan(&self, p: &TrojanParams) -> Result<Value, VpnError> {
        let mut out = json!({
            "type": "trojan",
            "server": p.server,
            "server_port": p.port,
            "password": p.password,
            "tls": self.build_tls_plain(&p.sni, &p.fingerprint, p.insecure)
        });

        if let Some(t) = self.build_transport(
            &p.network,
            &p.path,
            &p.host,
            &p.service_name,
            "",
        ) {
            out["transport"] = t;
        }

        Ok(out)
    }

    fn build_shadowsocks(&self, p: &ShadowsocksParams) -> Value {
        let mut out = json!({
            "type": "shadowsocks",
            "server": p.server,
            "server_port": p.port,
            "method": p.method,
            "password": p.password
        });

        if !p.plugin.is_empty() {
            out["plugin"] = json!(p.plugin);
            if !p.plugin_opts.is_empty() {
                out["plugin_opts"] = json!(p.plugin_opts);
            }
        }

        out
    }

    fn build_hysteria2(&self, p: &Hysteria2Params) -> Value {
        let insecure = self.effective_insecure(&p.sni, p.insecure);
        if insecure {
            log::warn!("subscription requested TLS bypass for hysteria2 (sni={})", p.sni);
        }

        let mut tls = json!({
            "enabled": true,
            "server_name": p.sni,
            "insecure": insecure
        });

        if self.quantum_resistant {
            tls["curve_preferences"] = self.pq_curves();
        }

        let mut out = json!({
            "type": "hysteria2",
            "server": p.server,
            "server_port": p.port,
            "password": p.password,
            "tls": tls
        });

        if !p.obfs.is_empty() {
            out["obfs"] = json!({
                "type": p.obfs,
                "password": p.obfs_password
            });
        }

        out
    }

    fn build_tuic(&self, p: &TuicParams) -> Value {
        let insecure = self.effective_insecure(&p.sni, p.insecure);
        if insecure {
            log::warn!("subscription requested TLS bypass for tuic (sni={})", p.sni);
        }

        let mut tls = json!({
            "enabled": true,
            "server_name": p.sni,
            "insecure": insecure,
            "alpn": ["h3"]
        });

        if self.quantum_resistant {
            tls["curve_preferences"] = self.pq_curves();
        }

        json!({
            "type": "tuic",
            "server": p.server,
            "server_port": p.port,
            "uuid": p.uuid,
            "password": p.password,
            "congestion_control": if p.congestion_control.is_empty() {
                "bbr"
            } else {
                p.congestion_control.as_str()
            },
            "tls": tls
        })
    }
}

impl Drop for ConfigGenerator {
    fn drop(&mut self) {
        self.bypass_apps.iter_mut().for_each(|s| s.zeroize());
        self.split_domains.iter_mut().for_each(|s| s.zeroize());
        self.split_ips.iter_mut().for_each(|s| s.zeroize());
        self.binary_path.zeroize();
        self.app_exe_path.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::{tunnel_rest_for_split, ConfigGenerator, SplitConfig, SplitMode};

    #[test]
    fn explicit_include_mode_survives_empty_rules() {
        let config = SplitConfig {
            mode: Some(SplitMode::Include),
            ..Default::default()
        };
        assert_eq!(config.resolved_mode(), SplitMode::Include);
    }

    #[test]
    fn mode_is_inferred_only_when_not_explicitly_set() {
        assert_eq!(SplitConfig::default().resolved_mode(), SplitMode::Off);
        assert_eq!(
            SplitConfig {
                domains: vec!["example.com".into()],
                ..Default::default()
            }
            .resolved_mode(),
            SplitMode::Exclude
        );
    }

    #[test]
    fn include_and_smart_modes_keep_unmatched_traffic_direct() {
        assert!(!tunnel_rest_for_split(SplitMode::Include, true, true));
        assert!(!tunnel_rest_for_split(SplitMode::Smart, true, true));
    }

    #[test]
    fn exclude_mode_still_tunnels_the_unmatched_remainder() {
        assert!(tunnel_rest_for_split(SplitMode::Exclude, true, false));
        assert!(tunnel_rest_for_split(SplitMode::Exclude, false, true));
        assert!(!tunnel_rest_for_split(SplitMode::Exclude, false, false));
    }

    #[test]
    fn ip_literal_sni_is_always_validation_relaxed() {
        let gen = ConfigGenerator::new(
            true,
            SplitConfig::default(),
            false,
            "sing-box.exe".into(),
            "app.exe".into(),
        );
        assert!(gen.effective_insecure("212.41.8.138", false));
        assert!(gen.effective_insecure("2606:4700::1111", false));
    }

    // sing-box treats an uTLS fingerprint it does not recognize as a fatal
    // config error, so one vendor name from a panel used to abort startup and
    // take every server with it.
    #[test]
    fn unknown_utls_fingerprints_degrade_to_a_supported_family() {
        assert_eq!(ConfigGenerator::normalise_fingerprint("hellofirefox_120"), "firefox");
        assert_eq!(ConfigGenerator::normalise_fingerprint("Firefox_Auto"), "firefox");
        assert_eq!(ConfigGenerator::normalise_fingerprint("chrome_120"), "chrome");
        assert_eq!(ConfigGenerator::normalise_fingerprint("safari_mobile"), "safari");
        assert_eq!(ConfigGenerator::normalise_fingerprint("random_auto"), "randomized");
        assert_eq!(ConfigGenerator::normalise_fingerprint("randomizedalpn"), "randomizedalpn");
        assert_eq!(ConfigGenerator::normalise_fingerprint("nonsense"), "chrome");
        assert_eq!(ConfigGenerator::normalise_fingerprint("  "), "chrome");
        // Supported names pass through untouched.
        assert_eq!(ConfigGenerator::normalise_fingerprint("ios"), "ios");
    }

    #[test]
    fn domain_sni_stays_strict_unless_explicitly_relaxed() {
        let mut gen = ConfigGenerator::new(
            true,
            SplitConfig::default(),
            false,
            "sing-box.exe".into(),
            "app.exe".into(),
        );
        assert!(!gen.effective_insecure("cdn.example.com", false));
        gen.allow_insecure = true;
        assert!(gen.effective_insecure("cdn.example.com", false));
    }
}
