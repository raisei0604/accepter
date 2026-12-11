use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::Duration;

use sysinfo::System;
use tungstenite::Message;

use crate::{
    lcu::LCU,
    status::{SharedStatus, Status},
};

const ACCEPT_DELAY: Duration = Duration::from_millis(2000);

pub fn start(status: SharedStatus, auto_accept: Arc<AtomicBool>) {
    thread::spawn(move || run(status, auto_accept));
}

fn run(status: SharedStatus, auto_accept: Arc<AtomicBool>) {
    let mut system = System::new().expect("Failed to create system object");

    loop {
        let Some((port, password)) = LCU::find_client(&mut system) else {
            set_status(&status, false, None);
            thread::sleep(Duration::from_secs(5));
            continue;
        };

        let Some(lcu) = LCU::new(port, password) else {
            thread::sleep(Duration::from_secs(5));
            continue;
        };

        let Some(mut socket) = lcu.open_websocket() else {
            thread::sleep(Duration::from_secs(5));
            continue;
        };

        let subscribe = r#"[5, "OnJsonApiEvent_lol-gameflow_v1_gameflow-phase"]"#;
        if socket.send(Message::text(subscribe)).is_err() {
            thread::sleep(Duration::from_secs(5));
            continue;
        }

        let phase = lcu.get_phase();
        on_phase(&lcu, &status, &auto_accept, phase);

        loop {
            match socket.read() {
                Ok(Message::Text(text)) => {
                    if let Some(phase) = LCU::parse_phase(text.as_str()) {
                        on_phase(&lcu, &status, &auto_accept, Some(phase));
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }

        set_status(&status, false, None);
    }
}

fn on_phase(lcu: &LCU, status: &SharedStatus, auto_accept: &AtomicBool, phase: Option<String>) {
    println!("phase: {phase:?}");

    let is_ready_check = phase.as_deref() == Some("ReadyCheck");
    set_status(status, true, phase);

    if is_ready_check && auto_accept.load(Ordering::Relaxed) {
        try_accept(lcu, auto_accept);
    }
}

fn set_status(status: &SharedStatus, connected: bool, phase: Option<String>) {
    *status.lock().unwrap() = Status { connected, phase };
}

fn try_accept(lcu: &LCU, auto_accept: &AtomicBool) {
    thread::sleep(ACCEPT_DELAY);

    if !auto_accept.load(Ordering::Relaxed) {
        return;
    }

    let Some(ready_check) = lcu.get_ready_check() else {
        return;
    };

    if ready_check["state"].as_str() != Some("InProgress") {
        // キャンセルされてたら
        return;
    }

    if matches!(
        ready_check["playerResponse"].as_str(),
        Some("Accepted" | "Declined")
    ) {
        // 承諾済のとき
        return;
    }

    if lcu.accept() {
        // 成功
    } else {
        // 失敗
    }
}
