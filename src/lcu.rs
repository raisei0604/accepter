use std::net::TcpStream;

use base64::{Engine, engine::general_purpose::STANDARD};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tungstenite::{
    Connector, WebSocket, client::IntoClientRequest, http::HeaderValue, stream::MaybeTlsStream,
};

pub type LcuSocket = WebSocket<MaybeTlsStream<TcpStream>>;

const RIOT_CERT: &[u8] = include_bytes!("../riotgames.pem");

pub struct LCU {
    port: u16,
    password: String,
    client: reqwest::blocking::Client,
    tls: native_tls::TlsConnector,
}

impl LCU {
    pub fn new(port: u16, password: String) -> Option<Self> {
        // HTTP用
        let http_cert = reqwest::Certificate::from_pem(RIOT_CERT).ok()?;
        let client = reqwest::blocking::Client::builder()
            .add_root_certificate(http_cert)
            .timeout(std::time::Duration::from_secs(2))
            .build()
            .ok()?;

        // WebSocket用
        let ws_cert = native_tls::Certificate::from_pem(RIOT_CERT).ok()?;
        let tls = native_tls::TlsConnector::builder()
            .add_root_certificate(ws_cert)
            .build()
            .ok()?;

        Some(Self {
            port,
            password,
            client,
            tls,
        })
    }

    pub fn find_client(system: &mut System) -> Option<(u16, String)> {
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );

        let pid = system
            .processes_by_exact_name("LeagueClientUx.exe".as_ref())
            .next()?
            .pid();

        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
        );
        let process = system.process(pid)?;

        let mut port: Option<u16> = None;
        let mut password: Option<String> = None;

        for arg in process.cmd() {
            let arg = arg.to_string_lossy();
            if let Some(value) = arg.strip_prefix("--app-port=") {
                port = value.parse::<u16>().ok();
            } else if let Some(value) = arg.strip_prefix("--remoting-auth-token=") {
                password = Some(value.to_string());
            }
        }

        Some((port?, password?))
    }

    pub fn open_websocket(&self) -> Option<LcuSocket> {
        let mut request = format!("wss://127.0.0.1:{}", self.port)
            .into_client_request()
            .ok()?;
        let token = STANDARD.encode(format!("riot:{}", self.password));
        let auth = HeaderValue::from_str(&format!("Basic {token}")).ok()?;

        request.headers_mut().insert("Authorization", auth);

        let stream = TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        let (socket, _response) = tungstenite::client_tls_with_config(
            request,
            stream,
            None,
            Some(Connector::NativeTls(self.tls.clone())),
        )
        .ok()?;

        Some(socket)
    }

    pub fn parse_phase(text: &str) -> Option<String> {
        let value: serde_json::Value = serde_json::from_str(text).ok()?;
        let phase: &str = value.get(2)?.get("data")?.as_str()?;

        Some(phase.to_string())
    }

    pub fn get_phase(&self) -> Option<String> {
        let url = format!(
            "https://127.0.0.1:{}/lol-gameflow/v1/gameflow-phase",
            self.port
        );
        let response = self
            .client
            .get(url)
            .basic_auth("riot", Some(&self.password))
            .send()
            .ok()?;
        response.json::<String>().ok()
    }

    pub fn get_ready_check(&self) -> Option<serde_json::Value> {
        let url = format!(
            "https://127.0.0.1:{}/lol-matchmaking/v1/ready-check",
            self.port
        );
        let response = self
            .client
            .get(url)
            .basic_auth("riot", Some(&self.password))
            .send()
            .ok()?;
        response.json::<serde_json::Value>().ok()
    }

    pub fn accept(&self) -> bool {
        let url = format!(
            "https://127.0.0.1:{}/lol-matchmaking/v1/ready-check/accept",
            self.port
        );
        match self
            .client
            .post(url)
            .basic_auth("riot", Some(&self.password))
            .send()
        {
            Ok(response) => response.status().is_success(),
            Err(_) => false,
        }
    }
}
