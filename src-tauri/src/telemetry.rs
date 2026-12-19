//! Živá telemetrie hry (Star Citizen Alpha 5.0+, oficiální lokální služba GameTelemetryService).
//!
//! Aplikace data jen ČTE: nikdy nevolá TriggerGameAction a nic ve hře neovládá.
//! Telemetrie zůstává v počítači hráče, nikam se neodesílá.
//! Připojení používá crates ze Star Citizen SDK (Cloud Imperium Games), viz THIRD_PARTY.md.

use std::sync::Mutex;
use std::time::Duration;

use sc_telemetry_client::stream::{self, ConnectionStatus, Dial, GameTask};
use sc_telemetry_client::{ContractLatch, Passphrase};
use sc_telemetry_proto::v1::{
    ActorCrewRole, ActorLocomotionState, ActorOperatorMode, GameState, LocationName,
    QuantumTravelState, TelemetryStreamResponse,
};
use serde_json::{json, Value};

pub const DEFAULT_PORT: u16 = 2942;
const KR_SERVICE: &str = "cz.haulingpyro.app";
const KR_USER: &str = "game-telemetry-passphrase";

/// Jak často se posílá stav do okna aplikace (hra posílá ~20 snímků/s, víc není potřeba).
pub const PUSH_EVERY: Duration = Duration::from_millis(500);

fn loc(l: &LocationName) -> Value {
    json!({ "id": l.id, "name": l.display_name })
}

/// Název hodnoty výčtu bez předpony, např. QUANTUM_TRAVEL_STATE_TRAVELING → TRAVELING.
fn enum_name<E: TryFrom<i32>>(v: i32, f: impl Fn(E) -> &'static str) -> String {
    let full = E::try_from(v).map(f).unwrap_or("UNSPECIFIED");
    for p in [
        "GAME_STATE_",
        "ACTOR_LOCOMOTION_STATE_",
        "ACTOR_CREW_ROLE_",
        "ACTOR_OPERATOR_MODE_",
        "QUANTUM_TRAVEL_STATE_",
    ] {
        if let Some(r) = full.strip_prefix(p) {
            return r.to_string();
        }
    }
    full.to_string()
}

pub fn status_json(s: &ConnectionStatus) -> Value {
    match s {
        ConnectionStatus::Disconnected { last_error } => {
            json!({ "st": "disconnected", "err": last_error })
        }
        ConnectionStatus::Connecting => json!({ "st": "connecting" }),
        ConnectionStatus::Connected => json!({ "st": "connected" }),
        ConnectionStatus::Stale => json!({ "st": "connecting" }),
        ConnectionStatus::Unauthenticated => json!({ "st": "unauth" }),
    }
}

/// Zjednodušený snímek pro okno aplikace. Obsahuje jen to, co aplikace zobrazuje.
pub fn snapshot(
    status: &ConnectionStatus,
    frame: Option<&TelemetryStreamResponse>,
    contract: &ContractLatch,
    life_seq: u64,
) -> Value {
    let mut out = status_json(status);
    let o = out.as_object_mut().expect("json object");
    o.insert("life".into(), json!(life_seq));
    let Some(f) = frame else { return out };

    if let Some(h) = &f.header {
        o.insert("t".into(), json!(h.game_time_unix_ms));
    }
    if let Some(g) = &f.game {
        o.insert(
            "game".into(),
            json!({
                "state": enum_name::<GameState>(g.state, |e| e.as_str_name()),
                "menu": g.menu_open,
                "mode": g.game_mode,
                "shard": g.debug.as_ref().and_then(|d| d.shard_name.clone()),
            }),
        );
    }
    if let Some(st) = f.actor.as_ref().and_then(|a| a.state.as_ref()) {
        let l = st.location.as_ref();
        o.insert(
            "actor".into(),
            json!({
                "uec": st.uec_balance,
                "loco": enum_name::<ActorLocomotionState>(st.locomotion, |e| e.as_str_name()),
                "role": enum_name::<ActorCrewRole>(st.crew_role, |e| e.as_str_name()),
                "mode": st.operator_mode.map(|m| enum_name::<ActorOperatorMode>(m, |e| e.as_str_name())),
                "seat": st.seat_name,
                "loc": l.map(|l| l.hierarchy.iter().map(loc).collect::<Vec<_>>()).unwrap_or_default(),
                "jur": l.and_then(|l| l.jurisdiction.as_ref()).map(loc),
                "armistice": l.map(|l| l.armistice_zone).unwrap_or(false),
            }),
        );
    }
    if let Some(v) = f.vehicle.as_ref().and_then(|v| v.state.as_ref()) {
        let ins = v
            .flight
            .as_ref()
            .and_then(|fl| fl.instruments.as_ref());
        let qt = v.quantum_travel.as_ref().map(|q| {
            json!({
                "state": enum_name::<QuantumTravelState>(q.state, |e| e.as_str_name()),
                "spool": q.spool_ratio,
                "calib": q.calibration_ratio,
                "dest": q.destination.as_ref().map(loc),
                "eta": q.eta_seconds,
                "rem": q.remaining_distance_m,
            })
        });
        o.insert(
            "ship".into(),
            json!({
                "name": v.name,
                "cls": v.class_name,
                "hp": v.health,
                "qfuel": ins.and_then(|i| i.quantum_fuel),
                "hfuel": ins.map(|i| i.hydrogen_fuel),
                "speed": ins.map(|i| i.speed),
                "qt": qt,
            }),
        );
    }
    if let Some(tc) = contract.current() {
        let d = tc.details.as_deref();
        o.insert(
            "contract".into(),
            json!({
                "rev": tc.revision,
                "pending": tc.pending(),
                "id": d.map(|d| d.contract_id.clone()),
                "title": d.map(|d| d.title.clone()),
                "giver": d.map(|d| d.giver_name.clone()),
                "obj": d.and_then(|d| d.current_objective.as_ref()).map(|ob| ob.text.clone()),
                "done": d.map(|d| d.objectives_completed),
                "total": d.map(|d| d.objectives_total),
                "ends": d.and_then(|d| d.ends_at_unix_ms),
            }),
        );
    }
    out
}

/* ===== uložení passphrase: Správce přihlašovacích údajů Windows (ne v čitelném souboru) ===== */

#[cfg(windows)]
fn kr() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KR_SERVICE, KR_USER).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn pass_store(p: Option<&str>, _mem: &mut Option<String>) -> Result<(), String> {
    let e = kr()?;
    match p {
        Some(p) => e.set_password(p).map_err(|e| e.to_string()),
        None => match e.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(err.to_string()),
        },
    }
}

#[cfg(windows)]
pub fn pass_load(_mem: &Option<String>) -> Option<String> {
    kr().ok()?.get_password().ok()
}

/* jinde než ve Windows jen v paměti (aplikace se vydává pro Windows) */
#[cfg(not(windows))]
pub fn pass_store(p: Option<&str>, mem: &mut Option<String>) -> Result<(), String> {
    let _ = (KR_SERVICE, KR_USER);
    *mem = p.map(str::to_owned);
    Ok(())
}

#[cfg(not(windows))]
pub fn pass_load(mem: &Option<String>) -> Option<String> {
    mem.clone()
}

/* ===== běh připojení ===== */

#[derive(Default)]
pub struct Tlm {
    pub inner: Mutex<Inner>,
}

#[derive(Default)]
pub struct Inner {
    task: Option<GameTask>,
    fwd: Option<tokio::task::JoinHandle<()>>,
    mem_pass: Option<String>,
}

impl Inner {
    pub fn stop(&mut self) {
        if let Some(t) = self.task.take() {
            t.abort();
        }
        if let Some(f) = self.fwd.take() {
            f.abort();
        }
    }
}

/// Spustí připojení a předávání snímků. `emit` dostane každý změněný snímek (nejvýš 2× za sekundu).
pub fn start<F>(inner: &mut Inner, addr: String, emit: F) -> Result<(), String>
where
    F: Fn(Value) + Send + 'static,
{
    let pass = pass_load(&inner.mem_pass)
        .ok_or_else(|| "Chybí passphrase – vlož ji v Nastavení.".to_string())?;
    let passphrase = Passphrase::parse(&pass).map_err(|e| e.to_string())?;
    if passphrase.is_none() {
        return Err("Chybí passphrase – vlož ji v Nastavení.".into());
    }
    inner.stop();

    let (senders, rx) = stream::channels();
    let task = stream::spawn(
        Dial {
            addr,
            passphrase,
            // po odmítnutí passphrase hra až 1 s odmítá vše – krátká pauza nevadí nikdy
            after_rejection: true,
            fast_until: None,
        },
        senders,
    );
    let fwd = tokio::spawn(async move {
        let mut tick = tokio::time::interval(PUSH_EVERY);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last = String::new();
        let mut quiet = 0u32;
        loop {
            tick.tick().await;
            let snap = {
                let status = rx.status.borrow().clone();
                let frames = rx.frames.borrow();
                let contract = rx.contract.borrow();
                let life = rx.life.borrow().seq;
                snapshot(&status, frames.as_ref(), &contract, life)
            };
            // čas hry se mění pořád – pro porovnání ho vynecháme
            let mut cmp = snap.clone();
            if let Some(o) = cmp.as_object_mut() {
                o.remove("t");
            }
            let key = cmp.to_string();
            quiet += 1;
            if key != last || quiet >= 10 {
                last = key;
                quiet = 0;
                emit(snap);
            }
        }
    });
    inner.task = Some(task);
    inner.fwd = Some(fwd);
    Ok(())
}

pub fn set_pass(inner: &mut Inner, p: &str) -> Result<(), String> {
    let parsed = Passphrase::parse(p).map_err(|e| e.to_string())?;
    if parsed.is_none() {
        return pass_store(None, &mut inner.mem_pass);
    }
    pass_store(Some(p.trim()), &mut inner.mem_pass)
}

pub fn has_pass(inner: &Inner) -> bool {
    pass_load(&inner.mem_pass).is_some_and(|p| !p.trim().is_empty())
}
