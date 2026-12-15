use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::engine::ConnectionHandles;
use crate::network::routing::RoutingManager;

const REFRESH_EVERY: Duration = Duration::from_secs(60);
const CANCEL_SLICE: Duration = Duration::from_secs(1);

#[derive(Clone)]
struct PinnedTarget {
    host: String,
    resolver: String,
    ips: Vec<String>,
}

static ACTIVE_CANCEL: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
static PINNED: Mutex<Option<PinnedTarget>> = Mutex::new(None);

pub fn cancel() {
    if let Some(flag) = ACTIVE_CANCEL.lock().unwrap().take() {
        flag.store(true, Ordering::SeqCst);
    }
    *PINNED.lock().unwrap() = None;
}

pub fn spawn(handles: &ConnectionHandles, host: String, resolver: String) {
    cancel();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let routing = Arc::clone(&handles.routing_manager);
    *ACTIVE_CANCEL.lock().unwrap() = Some(Arc::clone(&cancel_flag));
    *PINNED.lock().unwrap() = Some(PinnedTarget {
        host: host.clone(),
        resolver,
        ips: Vec::new(),
    });
    let started = std::thread::Builder::new()
        .name("server-pin-watchdog".into())
        .spawn(move || run(routing, cancel_flag));
    if let Err(e) = started {
        crate::util::net_debug_log(&format!("server pin: watchdog spawn failed: {}", e));
    }
}

pub fn refresh_now(handles: &ConnectionHandles) -> Result<bool, String> {
    tick(&handles.routing_manager)
}

fn tick(routing: &Mutex<RoutingManager>) -> Result<bool, String> {
    let target = match PINNED.lock().unwrap().clone() {
        Some(t) => t,
        None => return Ok(false),
    };

    {
        let routing = routing.lock().unwrap();
        if !routing.is_kill_switch_active() {
            return Ok(false);
        }
    }

    let mut fresh = crate::engine::resolve_server_ips_bootstrap(&target.host, &target.resolver)?;
    fresh.sort();
    fresh.dedup();

    let mut routing = routing.lock().unwrap();
    let still_current = PINNED
        .lock()
        .unwrap()
        .as_ref()
        .map(|t| t.host == target.host)
        .unwrap_or(false);
    if !still_current {
        return Ok(false);
    }
    let unchanged = !routing.server_rule_missing() && target.ips.as_slice() == fresh.as_slice();
    if unchanged {
        return Ok(false);
    }
    let resolved = routing
        .allow_server_ips(&fresh)
        .map_err(|e| e.to_string())?;
    drop(routing);
    if let Some(slot) = PINNED.lock().unwrap().as_mut() {
        slot.ips = fresh;
    }
    crate::util::net_debug_log(&format!(
        "server pin: allow-list refreshed for {} -> {}",
        target.host, resolved
    ));
    Ok(true)
}

fn run(routing: Arc<Mutex<RoutingManager>>, cancel: Arc<AtomicBool>) {
    crate::util::net_debug_log("server pin: watchdog armed");
    let slices = (REFRESH_EVERY.as_secs() / CANCEL_SLICE.as_secs()).max(1);
    loop {
        for _ in 0..slices {
            if cancel.load(Ordering::SeqCst) {
                crate::util::net_debug_log("server pin: watchdog stopped");
                return;
            }
            std::thread::sleep(CANCEL_SLICE);
        }
        if cancel.load(Ordering::SeqCst) {
            return;
        }

        let lockdown_active = routing
            .lock()
            .map(|r| r.is_kill_switch_active())
            .unwrap_or(true);
        if !lockdown_active {
            crate::util::net_debug_log("server pin: lockdown released, watchdog exiting");
            return;
        }

        match tick(&routing) {
            Ok(_) => {}
            Err(e) => {
                crate::util::net_debug_log(&format!(
                    "server pin: refresh failed, rule kept: {}",
                    e
                ));
            }
        }
    }
}
