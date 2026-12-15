use crate::error::VpnError;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{GUID, PWSTR};
use windows::Win32::Foundation::{BOOLEAN, ERROR_BUFFER_OVERFLOW, ERROR_SUCCESS};
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetAdaptersAddresses, GetIfEntry2, GetIfTable2, GetIpForwardTable2,
    GetIpInterfaceEntry, SetInterfaceDnsSettings, SetIpInterfaceEntry, DNS_INTERFACE_SETTINGS,
    DNS_INTERFACE_SETTINGS_VERSION1, DNS_SETTING_NAMESERVER, GAA_FLAG_SKIP_ANYCAST,
    GAA_FLAG_SKIP_MULTICAST, GAA_FLAG_SKIP_UNICAST, IP_ADAPTER_ADDRESSES_LH, MIB_IF_ROW2,
    MIB_IF_TABLE2, MIB_IPFORWARD_TABLE2, MIB_IPINTERFACE_ROW,
};
use windows::Win32::NetworkManagement::Ndis::{IfOperStatusUp, NET_LUID_LH};
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6, SOCKADDR_IN};

const TUN_ADAPTER_ALIAS: &str = "wawity-tun0";

const VIRTUAL_ADAPTER_MARKERS: &[&str] = &[
    "wintun",
    "wireguard",
    "tap",
    "tun ",
    "openvpn",
    "hyper-v",
    "vmware",
    "virtualbox",
    "loopback",
    "bluetooth",
    "hamachi",
    "radmin",
];

#[derive(Debug, Clone)]
pub struct AdapterInfo {
    pub alias: String,
    pub description: String,
    pub is_up: bool,
    pub guid: GUID,
}

fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn is_virtual_adapter(description: &str) -> bool {
    let lower = description.to_lowercase();
    VIRTUAL_ADAPTER_MARKERS.iter().any(|m| lower.contains(m))
}

pub fn list_adapters() -> Option<Vec<AdapterInfo>> {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if !unsafe { GetIfTable2(&mut table) }.is_ok() || table.is_null() {
        return None;
    }
    let mut rows = Vec::new();
    unsafe {
        let count = (*table).NumEntries as usize;
        let base = (*table).Table.as_ptr();
        for i in 0..count {
            let row = &*base.add(i);
            rows.push(AdapterInfo {
                alias: wide_to_string(&row.Alias),
                description: wide_to_string(&row.Description),
                is_up: row.OperStatus == IfOperStatusUp,
                guid: row.InterfaceGuid,
            });
        }
        let _ = FreeMibTable(table as *const _);
    }
    Some(rows)
}

pub fn wintun_adapter_present() -> bool {
    list_adapters()
        .map(|rows| {
            rows.iter()
                .any(|a| a.is_up && a.alias.eq_ignore_ascii_case(TUN_ADAPTER_ALIAS))
        })
        .unwrap_or(false)
}

pub fn tun_adapter_exists() -> bool {
    tun_adapter_registered().unwrap_or(false)
}

pub fn tun_adapter_registered() -> Result<bool, String> {
    let rows = list_adapters().ok_or("Cannot read the Windows interface table")?;
    Ok(rows.iter().any(|a| a.alias.eq_ignore_ascii_case(TUN_ADAPTER_ALIAS)))
}

pub fn adapter_summary() -> String {
    match list_adapters() {
        Some(rows) => rows
            .iter()
            .filter(|a| a.is_up)
            .map(|a| format!("{} [{}]", a.alias, a.description))
            .collect::<Vec<_>>()
            .join("; "),
        None => "interface table unavailable".into(),
    }
}

pub fn wait_for_wintun_teardown(timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if !wintun_adapter_present() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(40));
    }
}

pub fn wait_for_tun_adapter_teardown(timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(adapters) = list_adapters() {
            if !adapters
                .iter()
                .any(|a| a.alias.eq_ignore_ascii_case(TUN_ADAPTER_ALIAS))
            {
                return true;
            }
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn tun_removal_script() -> String {
    let name = TUN_ADAPTER_ALIAS.replace('\'', "''");
    format!(
        r#"$ErrorActionPreference='Stop';
        $adapters=@(Get-NetAdapter -IncludeHidden | Where-Object {{ $_.Name -eq '{0}' }});
        foreach($a in $adapters) {{
            $deviceId=[string]$a.PnPDeviceID;
            $expected='SWD\Wintun\'+([guid]$a.InterfaceGuid).ToString('B');
            if(-not [string]::Equals($deviceId,$expected,[StringComparison]::OrdinalIgnoreCase)) {{
                throw ('Refusing to remove a non-Wintun device: '+$deviceId);
            }}
            & "$env:SystemRoot\System32\pnputil.exe" /remove-device $deviceId;
            if($LASTEXITCODE -ne 0) {{
                throw ('PnP removal failed with exit code '+$LASTEXITCODE);
            }}
            $deadline=[DateTime]::UtcNow.AddSeconds(10);
            do {{
                $present=@(Get-PnpDevice -PresentOnly -Class Net | Where-Object {{
                    [string]::Equals($_.InstanceId,$deviceId,[StringComparison]::OrdinalIgnoreCase)
                }});
                $named=@(Get-NetAdapter -IncludeHidden | Where-Object {{ $_.Name -eq '{0}' }});
                if(@($named | Where-Object {{ [guid]$_.InterfaceGuid -ne [guid]$a.InterfaceGuid }}).Count -gt 0) {{
                    throw ('Another device acquired the TUN name during recovery: '+$deviceId);
                }}
                if($present.Count -eq 0) {{
                    break;
                }}
                if([DateTime]::UtcNow -ge $deadline) {{
                    throw ('Wintun PnP device is still present after removal: '+$deviceId+
                           '; status='+($present.Status -join ',')+
                           '; adapter='+($named.Status -join ','));
                }}
                Start-Sleep -Milliseconds 250;
            }} while($true);
        }}"#,
        name
    )
}

pub fn reclaim_tun_adapter_if_stale(singbox_running: bool) -> Result<(), String> {
    if singbox_running {
        return Err("Cannot reclaim the TUN adapter while sing-box is running".into());
    }
    let cleanup = tun_removal_script();
    let output = crate::util::run_ps_script(&cleanup, Duration::from_secs(25))?;
    if !output.status.success() {
        return Err(format!(
            "Wintun device removal failed: {}\n{}",
            String::from_utf8_lossy(&output.stdout).trim(),
            String::from_utf8_lossy(&output.stderr).trim(),
        ));
    }
    if !wait_for_tun_adapter_teardown(Duration::from_millis(500)) {
        crate::util::net_debug_log(
            "TUN PnP device removed; IP interface table is still refreshing",
        );
    }
    Ok(())
}

#[cfg(test)]
mod recovery_tests {
    use super::*;

    #[test]
    fn removal_script_only_removes_owned_wintun_and_propagates_failures() {
        let cleanup = tun_removal_script().replace(
            r#"& "$env:SystemRoot\System32\pnputil.exe""#,
            "Invoke-TestPnputil",
        );
        assert!(!cleanup.contains("pnputil.exe"));
        let immediate_timeout = cleanup.replace("AddSeconds(10)", "AddMilliseconds(0)");
        let script = format!(
            r#"$ErrorActionPreference='Stop';
            function Get-NetAdapter {{ param([switch]$IncludeHidden) $script:adapters }}
            function Invoke-TestPnputil {{
                $script:removed += $args[1];
                $global:LASTEXITCODE=$script:pnpExit;
                if($script:replaceAdapter) {{
                    $script:adapters=@([pscustomobject]@{{Name='wawity-tun0'; InterfaceGuid=[guid]::NewGuid()}});
                }}
            }}
            function Get-PnpDevice {{
                param([switch]$PresentOnly,[string]$Class)
                if(-not $PresentOnly -or $Class -ne 'Net') {{ throw 'Expected present-only Net lookup' }};
                $script:pnpPolls++;
                if($script:pending -gt 0) {{
                    $script:pending--;
                    [pscustomobject]@{{InstanceId=$script:device; Status='OK'}};
                }}
            }}
            $guid='{{11111111-1111-1111-1111-111111111111}}';
            $script:device='SWD\Wintun\'+$guid;
            $ours=[pscustomobject]@{{Name='wawity-tun0'; InterfaceGuid=$guid; PnPDeviceID=$device}};
            $other=[pscustomobject]@{{Name='another-vpn'; InterfaceGuid=$guid; PnPDeviceID=$device}};
            $script:adapters=@($ours,$other); $script:removed=@(); $script:pnpExit=0;
            $script:pending=2; $script:pnpPolls=0; $script:replaceAdapter=$false;
            & {{ {0} }};
            if($script:removed.Count -ne 1 -or $script:removed[0] -ne $device) {{ throw 'Wrong device targeted' }};
            if($script:pnpPolls -ne 3) {{ throw 'Did not await asynchronous removal' }};
            if($script:adapters.Count -ne 2) {{ throw 'Cached interface test unexpectedly changed the IP table' }};
            $script:adapters=@(); $script:removed=@();
            & {{ {0} }};
            if($script:removed.Count -ne 0) {{ throw 'Removed absent device' }};
            $ours.PnPDeviceID='PCI\NOT-WINTUN'; $script:adapters=@($ours); $refused=$false;
            try {{ & {{ {0} }} }} catch {{ $refused=$true }};
            if(-not $refused -or $script:removed.Count -ne 0) {{ throw 'Non-Wintun device was accepted' }};
            $ours.PnPDeviceID=$device; $script:pnpExit=5; $failed=$false;
            try {{ & {{ {0} }} }} catch {{ $failed=$true }};
            if(-not $failed) {{ throw 'PnP failure was ignored' }};
            $script:pnpExit=0; $script:replaceAdapter=$true; $refused=$false;
            try {{ & {{ {0} }} }} catch {{ $refused=$true }};
            if(-not $refused) {{ throw 'Replacement adapter was accepted' }};
            $script:replaceAdapter=$false; $script:adapters=@($ours); $script:pending=100; $failed=$false;
            try {{ & {{ {1} }} }} catch {{ $failed=$true }};
            if(-not $failed) {{ throw 'A still-present PnP device was accepted' }}"#,
            cleanup, immediate_timeout
        );
        let output = crate::util::run_ps_script(&script, Duration::from_secs(15)).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

pub fn tun_interface_alias(candidate: &str) -> Option<String> {
    let rows = list_adapters()?;
    for adapter in &rows {
        if adapter.is_up && adapter.alias.eq_ignore_ascii_case(candidate) {
            return Some(adapter.alias.clone());
        }
    }
    for adapter in &rows {
        if adapter.is_up && adapter.description.to_lowercase().contains("wintun") {
            return Some(adapter.alias.clone());
        }
    }
    Some(candidate.to_string())
}

pub fn active_tun_interface_alias(candidate: &str) -> Option<String> {
    let rows = list_adapters()?;
    rows.iter()
        .find(|adapter| adapter.is_up && adapter.alias.eq_ignore_ascii_case(candidate))
        .map(|adapter| adapter.alias.clone())
}

pub fn default_physical_interface() -> Option<String> {
    let mut table: *mut MIB_IPFORWARD_TABLE2 = std::ptr::null_mut();
    if !unsafe { GetIpForwardTable2(AF_INET, &mut table) }.is_ok() || table.is_null() {
        return None;
    }
    let mut best: Option<(u64, String)> = None;
    unsafe {
        let count = (*table).NumEntries as usize;
        let base = (*table).Table.as_ptr();
        for i in 0..count {
            let route = &*base.add(i);
            if route.DestinationPrefix.PrefixLength != 0 {
                continue;
            }
            let mut ifrow = MIB_IF_ROW2::default();
            ifrow.InterfaceLuid = route.InterfaceLuid;
            if !GetIfEntry2(&mut ifrow).is_ok() {
                continue;
            }
            if ifrow.OperStatus != IfOperStatusUp {
                continue;
            }
            let description = wide_to_string(&ifrow.Description);
            if is_virtual_adapter(&description) {
                continue;
            }
            let alias = wide_to_string(&ifrow.Alias);
            if alias.trim().is_empty() {
                continue;
            }
            if alias.eq_ignore_ascii_case(TUN_ADAPTER_ALIAS) {
                continue;
            }
            let mut ipif = MIB_IPINTERFACE_ROW::default();
            ipif.Family = AF_INET;
            ipif.InterfaceLuid = route.InterfaceLuid;
            let iface_metric = if GetIpInterfaceEntry(&mut ipif).is_ok() {
                ipif.Metric as u64
            } else {
                0
            };
            let total_metric = route.Metric as u64 + iface_metric;
            match &best {
                Some((metric, _)) if *metric <= total_metric => {}
                _ => best = Some((total_metric, alias)),
            }
        }
        let _ = FreeMibTable(table as *const _);
    }
    best.map(|(_, alias)| alias)
}

pub fn physical_interface_ipv4() -> Option<std::net::Ipv4Addr> {
    let alias = default_physical_interface()?;
    let mut size: u32 = 16384;
    unsafe {
        for _ in 0..3 {
            let mut buf = vec![0u8; size as usize];
            let head = buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH;
            let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
            let status = GetAdaptersAddresses(AF_INET.0 as u32, flags, None, Some(head), &mut size);
            if status == ERROR_BUFFER_OVERFLOW.0 {
                continue;
            }
            if status != ERROR_SUCCESS.0 {
                return None;
            }
            let mut node = head;
            while !node.is_null() {
                let adapter = &*node;
                let name = adapter.FriendlyName.to_string().unwrap_or_default();
                if adapter.OperStatus == IfOperStatusUp && name.eq_ignore_ascii_case(&alias) {
                    let mut uni = adapter.FirstUnicastAddress;
                    while !uni.is_null() {
                        let sockaddr = (*uni).Address.lpSockaddr;
                        if !sockaddr.is_null() && (*sockaddr).sa_family == AF_INET {
                            let v4 = &*(sockaddr as *const SOCKADDR_IN);
                            let octets = v4.sin_addr.S_un.S_addr.to_ne_bytes();
                            let ip = std::net::Ipv4Addr::new(
                                octets[0], octets[1], octets[2], octets[3],
                            );
                            if !ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified() {
                                return Some(ip);
                            }
                        }
                        uni = (*uni).Next;
                    }
                }
                node = adapter.Next;
            }
            return None;
        }
    }
    None
}

pub fn physical_dns_servers(alias: &str) -> Vec<String> {
    let mut servers: Vec<String> = Vec::new();
    let mut size: u32 = 16384;
    unsafe {
        for _ in 0..3 {
            let mut buf = vec![0u8; size as usize];
            let head = buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH;
            let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_UNICAST;
            let status = GetAdaptersAddresses(AF_INET.0 as u32, flags, None, Some(head), &mut size);
            if status == ERROR_BUFFER_OVERFLOW.0 {
                continue;
            }
            if status != ERROR_SUCCESS.0 {
                return servers;
            }
            let mut node = head;
            while !node.is_null() {
                let adapter = &*node;
                let name = adapter.FriendlyName.to_string().unwrap_or_default();
                if adapter.OperStatus == IfOperStatusUp
                    && name.eq_ignore_ascii_case(alias)
                    && !name.eq_ignore_ascii_case(TUN_ADAPTER_ALIAS)
                {
                    let mut dns_node = adapter.FirstDnsServerAddress;
                    while !dns_node.is_null() {
                        let sockaddr = (*dns_node).Address.lpSockaddr;
                        if !sockaddr.is_null() && (*sockaddr).sa_family == AF_INET {
                            let v4 = &*(sockaddr as *const SOCKADDR_IN);
                            let octets = v4.sin_addr.S_un.S_addr.to_ne_bytes();
                            let ip = format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3]);
                            let usable = !ip.starts_with("127.")
                                && !ip.starts_with("169.254.")
                                && ip != "0.0.0.0"
                                && ip != "172.19.0.2"
                                && !servers.contains(&ip);
                            if usable {
                                servers.push(ip);
                            }
                        }
                        dns_node = (*dns_node).Next;
                    }
                }
                node = adapter.Next;
            }
            break;
        }
    }
    servers
}

pub fn set_interface_dns(alias: &str, nameserver: &str) -> Result<(), VpnError> {
    let rows = list_adapters()
        .ok_or_else(|| VpnError::NetworkError("interface table unavailable".into()))?;
    let target = rows
        .iter()
        .find(|a| a.alias.eq_ignore_ascii_case(alias))
        .ok_or_else(|| VpnError::NetworkError(format!("interface {} not found", alias)))?;
    let mut server_wide: Vec<u16> = nameserver.encode_utf16().chain(std::iter::once(0)).collect();
    let settings = DNS_INTERFACE_SETTINGS {
        Version: DNS_INTERFACE_SETTINGS_VERSION1,
        Flags: DNS_SETTING_NAMESERVER as u64,
        Domain: PWSTR::null(),
        NameServer: PWSTR(server_wide.as_mut_ptr()),
        SearchList: PWSTR::null(),
        RegistrationEnabled: 0,
        RegisterAdapterName: 0,
        EnableLLMNR: 0,
        QueryAdapterName: 0,
        ProfileNameServer: PWSTR::null(),
    };
    let status = unsafe { SetInterfaceDnsSettings(target.guid, &settings) };
    if status.is_ok() {
        Ok(())
    } else {
        Err(VpnError::NetworkError(format!(
            "set dns on {} failed: {:?}",
            alias, status
        )))
    }
}

pub fn set_tun_metric_zero() -> bool {
    set_ip_interface_metric_zero(AF_INET)
}

pub fn set_tun_metric_zero_v6() -> bool {
    set_ip_interface_metric_zero(AF_INET6)
}

fn set_ip_interface_metric_zero(family: windows::Win32::Networking::WinSock::ADDRESS_FAMILY) -> bool {
    let rows = match list_adapters() {
        Some(rows) if !rows.is_empty() => rows,
        _ => return false,
    };
    let target = match rows
        .iter()
        .find(|a| a.alias.eq_ignore_ascii_case(TUN_ADAPTER_ALIAS))
    {
        Some(t) => t,
        None => return false,
    };
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    let luid = unsafe {
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            NET_LUID_LH::default()
        } else {
            let count = (*table).NumEntries as usize;
            let base = (*table).Table.as_ptr();
            let mut found = NET_LUID_LH::default();
            for i in 0..count {
                let row = &*base.add(i);
                if row.InterfaceGuid == target.guid {
                    found = row.InterfaceLuid;
                    break;
                }
            }
            let _ = FreeMibTable(table as *const _);
            found
        }
    };
    if unsafe { luid.Value } == 0 {
        return false;
    }
    let mut row = MIB_IPINTERFACE_ROW::default();
    row.Family = family;
    row.InterfaceLuid = luid;
    let mut known = false;
    if unsafe { GetIpInterfaceEntry(&mut row) }.is_ok() {
        known = true;
    }
    if !known {
        return false;
    }
    row.UseAutomaticMetric = BOOLEAN(0);
    row.Metric = 0;
    let status = unsafe { SetIpInterfaceEntry(&mut row) };
    let stack = if family == AF_INET { "IPv4" } else { "IPv6" };
    if status.is_ok() {
        crate::util::net_debug_log(&format!(
            "tun metric: pinned wawity-tun0 {} metric to 0 (luid {}, auto-metric off)",
            stack,
            unsafe { luid.Value }
        ));
        true
    } else {
        crate::util::net_debug_log(&format!(
            "tun metric: SetIpInterfaceEntry failed for wawity-tun0 {}: {:?}",
            stack, status
        ));
        false
    }
}
