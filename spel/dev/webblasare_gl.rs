// WebGL-grenen: kopia av dev/webblasare.rs med WebGL påslaget (SwiftShader, mjukvara) – kopia så att main-filen inte ändras.
// Modul (#[path]): en riktig huvudlös Chrome som man kan VÄNTA på (rx:s rendered_dom tar DOM:en vid load-händelsen,
// före wasm och asynkron laddning). Chrome DevTools-protokollet över en websocket: öppna en sida, vänta tills ett
// uttryck är sant (i verklig tid), läs värden, ta en skärmbild. Uttrycken genereras med genco (quote!), inte för hand.
// Kräver i skriptets [dependencies]: tungstenite, serde_json, base64.
use std::io::{Read, Write};

pub struct Flik { ws: tungstenite::WebSocket<std::net::TcpStream>, id: u64, chrome: std::process::Child, fel: Vec<String> }

fn http_get(port: u16, vag: &str) -> Option<String> {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).ok()?;
    s.set_read_timeout(Some(std::time::Duration::from_secs(2))).ok()?;
    write!(s, "GET {vag} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n").ok()?;
    let mut t = String::new(); let _ = s.read_to_string(&mut t);
    t.split_once("\r\n\r\n").map(|x| x.1.to_string())
}

/// provens egna Chrome-profiler (/tmp/chrome-cdp-PROCESS-PORT) tas bort när provet som gjorde dem inte längre kör
fn stada_profiler() {
    for p in std::fs::read_dir("/tmp").into_iter().flatten().flatten() {
        let namn = p.file_name().to_string_lossy().to_string();
        let Some(rest) = namn.strip_prefix("chrome-cdp-") else { continue };
        let pid = rest.split('-').next().unwrap_or("");
        if !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()) && !std::path::Path::new(&format!("/proc/{pid}")).exists() { let _ = std::fs::remove_dir_all(p.path()); }
    }
}
impl Flik {
    /// startar Chrome med sidan (fil eller fil?fråga), w × h bildpunkter
    pub fn oppna(sida: &str, w: u32, h: u32) -> Result<Flik, String> {
        let (fil, fraga) = sida.split_once('?').map(|(a, b)| (a, format!("?{b}"))).unwrap_or((sida, String::new()));
        let abs = std::fs::canonicalize(fil).map_err(|e| format!("{fil}: {e}"))?;
        // en ledig port och en egen profil per flik (2026-12-21): porten räknades ur processnumret, och två prov kunde få samma –
        // då styrde det ena provet det andras Chrome. setpriv: Chrome dör med provet, också när ett prov avslutas utan att städa
        let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map_err(|e| e.to_string())?.port();
        stada_profiler();
        let profil = format!("/tmp/chrome-cdp-{}-{port}", std::process::id());
        let chrome = std::process::Command::new("setpriv")
            .args(["--pdeathsig", "KILL", "google-chrome", "--headless=new", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist", "--no-sandbox", "--hide-scrollbars", &format!("--window-size={w},{h}"),
                   &format!("--remote-debugging-port={port}"), &format!("--user-data-dir={profil}"), &format!("file://{}{fraga}", abs.display())])
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().map_err(|e| format!("setpriv google-chrome: {e}"))?;
        let start = std::time::Instant::now();
        let ws_url = loop {
            if let Some(lista) = http_get(port, "/json/list") {
                let v: serde_json::Value = serde_json::from_str(&lista).unwrap_or_default();
                if let Some(u) = v.as_array().and_then(|a| a.iter().find(|t| t["type"] == "page")).and_then(|t| t["webSocketDebuggerUrl"].as_str()) { break u.to_string(); }
            }
            if start.elapsed().as_secs() > 20 { return Err("Chrome svarade inte på 20 s".into()); }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        let vag = ws_url.splitn(4, '/').nth(3).unwrap_or("").to_string();
        let tcp = std::net::TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
        let (ws, _) = tungstenite::client::client(format!("ws://127.0.0.1:{port}/{vag}"), tcp).map_err(|e| e.to_string())?;
        let mut f = Flik { ws, id: 0, chrome, fel: vec![] };
        f.anrop("Runtime.enable", serde_json::json!({}))?;
        Ok(f)
    }
    pub fn anrop(&mut self, metod: &str, param: serde_json::Value) -> Result<serde_json::Value, String> {
        self.id += 1; let id = self.id;
        self.ws.send(tungstenite::Message::text(serde_json::json!({"id": id, "method": metod, "params": param}).to_string())).map_err(|e| e.to_string())?;
        loop {
            let m = self.ws.read().map_err(|e| e.to_string())?;
            let Ok(v) = serde_json::from_str::<serde_json::Value>(m.to_text().unwrap_or("")) else { continue };
            if v["method"] == "Runtime.exceptionThrown" { self.fel.push(v["params"]["exceptionDetails"]["exception"]["description"].as_str().or(v["params"]["exceptionDetails"]["text"].as_str()).unwrap_or("?").to_string()); }
            if v["id"] == id { return if v["error"].is_null() { Ok(v["result"].clone()) } else { Err(v["error"].to_string()) }; }
        }
    }
    /// värdet av ett uttryck (genererat med genco) som JSON
    pub fn varde(&mut self, uttryck: &str) -> Result<serde_json::Value, String> {
        let r = self.anrop("Runtime.evaluate", serde_json::json!({"expression": uttryck, "returnByValue": true, "awaitPromise": true}))?;
        Ok(r["result"]["value"].clone())
    }
    /// vänta (verklig tid) tills uttrycket är sant; false efter `sek` sekunder
    pub fn vanta(&mut self, uttryck: &str, sek: f32) -> Result<bool, String> {
        let start = std::time::Instant::now();
        while start.elapsed().as_secs_f32() < sek { if self.varde(uttryck)? == serde_json::Value::Bool(true) { return Ok(true); } std::thread::sleep(std::time::Duration::from_millis(150)); }
        Ok(false)
    }
    pub fn skarmbild(&mut self, ut: &str) -> Result<(), String> {
        use base64::Engine;
        let r = self.anrop("Page.captureScreenshot", serde_json::json!({"format": "png"}))?;
        let b = base64::engine::general_purpose::STANDARD.decode(r["data"].as_str().unwrap_or("")).map_err(|e| e.to_string())?;
        std::fs::write(ut, b).map_err(|e| e.to_string())
    }
    /// ofångade JavaScript-fel hittills
    pub fn js_fel(&self) -> &[String] { &self.fel }
}
impl Drop for Flik { fn drop(&mut self) { let _ = self.chrome.kill(); let _ = self.chrome.wait(); } }
