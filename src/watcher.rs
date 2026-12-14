use std::thread;
use std::time::Duration;

use nwg::NoticeSender;
use sysinfo::System;
use tungstenite::Message;

use crate::{
    config::SharedConfig,
    lcu::LCU,
    status::{SharedStatus, Status},
};

const ACCEPT_DELAY: Duration = Duration::from_millis(2000);
const SUBSCRIBE: &str = r#"[5, "OnJsonApiEvent_lol-gameflow_v1_gameflow-phase"]"#;
const READY_CHECK: Option<&str> = Some("ReadyCheck");

pub struct Watcher {
    config: SharedConfig,
    status: SharedStatus,
    sender: NoticeSender,
}

impl Watcher {
    pub fn start(config: SharedConfig, status: SharedStatus, sender: NoticeSender) {
        let watcher = Self {
            config,
            status,
            sender,
        };
        thread::spawn(move || watcher.run());
    }

    fn run(&self) {
        let mut system = System::new().expect("Failed to create system object");

        loop {
            let Some((port, password)) = LCU::find_client(&mut system) else {
                self.set_status(false, None);
                Self::sleep();
                continue;
            };

            let Some(lcu) = LCU::new(port, password) else {
                Self::sleep();
                continue;
            };

            let Some(mut socket) = lcu.open_websocket() else {
                Self::sleep();
                continue;
            };

            if socket.send(Message::text(SUBSCRIBE)).is_err() {
                Self::sleep();
                continue;
            }

            let phase = lcu.get_phase();
            self.on_phase(&lcu, phase);

            loop {
                match socket.read() {
                    Ok(Message::Text(text)) => {
                        if let Some(phase) = LCU::parse_phase(text.as_str()) {
                            self.on_phase(&lcu, Some(phase));
                        }
                    }
                    Ok(_) => {}
                    Err(_) => break,
                }
            }

            self.set_status(false, None);
        }
    }

    fn sleep() {
        thread::sleep(Duration::from_secs(5));
    }

    fn on_phase(&self, lcu: &LCU, phase: Option<String>) {
        println!("phase: {phase:?}");

        let is_ready_check = phase.as_deref() == READY_CHECK;
        self.set_status(true, phase);

        if is_ready_check && self.config.lock().unwrap().auto_accept {
            self.try_accept(lcu);
        }
    }

    fn set_status(&self, connected: bool, phase: Option<String>) {
        let new_status = Status { connected, phase };

        {
            let mut current = self.status.lock().unwrap();
            if *current == new_status {
                return;
            } else {
                *current = new_status;
            }
        }

        self.sender.notice();
    }

    fn try_accept(&self, lcu: &LCU) {
        thread::sleep(ACCEPT_DELAY);

        if !self.config.lock().unwrap().auto_accept {
            return;
        };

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
}
