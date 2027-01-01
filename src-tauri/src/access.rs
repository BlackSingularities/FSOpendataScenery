//! Dostęp do aplikacji (donationware): logowanie kodem z maila na redzikowski.com i jeden token wspólny dla
//! aplikacji do MSFS (LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit, FS Opendata Scenery).
//!
//! Token leży w `%APPDATA%\Redzikowski\msfs-access.json`: `{email, token, checkedAt}`. Ten sam plik czytają
//! i zapisują wszystkie cztery programy – kod wpisany w jednym odblokowuje pozostałe na tym komputerze.
//! Zmieniasz format albo folder? Zmień go też w pozostałych aplikacjach. Ten moduł jest taki sam w FS Addon
//! Toolkit i FS Opendata Scenery, poza stałymi `APP` i `ALLOWED`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BASE: &str = "https://redzikowski.com/api/msfs-app";
const APP: &str = "fsopendatascenery";
/// Polecenia działające bez dostępu: ustawienia, aktualizacje i eksport projektów.
const ALLOWED: &[&str] = &["app_info", "get_settings", "save_settings", "check_update", "install_update", "list_projects", "export_project"];

/// Bez internetu aplikacja działa tyle od ostatniego potwierdzenia dostępu.
const OFFLINE_MS: i64 = 30 * 24 * 3600 * 1000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Saved {
    #[serde(default)]
    email: String,
    #[serde(default)]
    token: String,
    /// Kiedy serwer ostatnio potwierdził dostęp (ms od epoki Unix); 0 – jeszcze nie.
    #[serde(default)]
    checked_at: i64,
}

impl Saved {
    /// Potwierdzony niedawno – wolno działać bez pytania serwera. Dzień zapasu na przestawiony zegar.
    fn fresh(&self, now: i64) -> bool {
        self.checked_at > 0 && self.checked_at <= now + 24 * 3600 * 1000 && now - self.checked_at < OFFLINE_MS
    }
}

struct Memory {
    saved: Option<Saved>,
    /// Tokeny odrzucone przez serwer albo wylogowane – nie pytaj o nie drugi raz.
    rejected: Vec<String>,
}

static UNLOCKED: AtomicBool = AtomicBool::new(false);
static MEMORY: Mutex<Memory> = Mutex::new(Memory { saved: None, rejected: Vec::new() });

fn memory() -> MutexGuard<'static, Memory> {
    MEMORY.lock().unwrap_or_else(|e| e.into_inner())
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn config() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

fn shared_file() -> PathBuf {
    config().join("Redzikowski").join("msfs-access.json")
}

fn read(path: &Path) -> Option<Saved> {
    let s: Saved = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    (!s.token.is_empty()).then_some(s)
}

fn write(path: &Path, s: &Saved) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(s)?)?;
    std::fs::rename(tmp, path)
}

/// Dostęp ze wspólnego pliku, o ile serwer go jeszcze nie odrzucił.
fn shared() -> Option<Saved> {
    let s = read(&shared_file())?;
    (!memory().rejected.contains(&s.token)).then_some(s)
}

/// Nie używaj więcej tego tokenu; wspólny plik znika, o ile nadal jest w nim ten token.
fn reject(token: &str) {
    {
        let mut m = memory();
        m.rejected.push(token.to_string());
        if m.saved.as_ref().is_some_and(|s| s.token == token) {
            m.saved = None;
        }
    }
    if read(&shared_file()).is_some_and(|s| s.token == token) {
        let _ = std::fs::remove_file(shared_file());
    }
}

fn accept(s: Saved) {
    let _ = write(&shared_file(), &s);
    memory().saved = Some(s);
    UNLOCKED.store(true, Ordering::Relaxed);
}

/// Przed budową okna: dostęp potwierdzony w ostatnich 30 dniach odblokowuje od razu.
pub fn init() {
    // LiDAR Terrain Manager do wersji 0.7 trzymał token tylko u siebie
    let saved = shared().or_else(|| read(&config().join("LidarTerrainManager").join("settings.json")).map(|s| Saved { checked_at: 0, ..s }));
    UNLOCKED.store(saved.as_ref().is_some_and(|s| s.fresh(now_ms())), Ordering::Relaxed);
    memory().saved = saved;
}

/// Czy wolno wykonać polecenie interfejsu.
pub fn allows(cmd: &str) -> bool {
    UNLOCKED.load(Ordering::Relaxed) || cmd.starts_with("access_") || ALLOWED.contains(&cmd)
}

#[derive(Debug)]
enum Fail {
    /// Serwer odmówił: kod przyczyny i jego tekst (po angielsku).
    Denied(String, String),
    /// Brak sieci albo awaria serwera: nic nie wiadomo o dostępie.
    Offline,
}

impl Fail {
    fn json(&self) -> Value {
        match self {
            Fail::Denied(code, message) => json!({ "code": code, "message": message }),
            Fail::Offline => json!({ "code": "offline", "message": "" }),
        }
    }
}

fn client() -> Result<reqwest::Client, Fail> {
    reqwest::Client::builder()
        .user_agent(concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|_| Fail::Offline)
}

/// Odmowa liczy się tylko z naszym polem „error” – inaczej odpowiedziało coś innego (np. hotelowe Wi-Fi).
fn denied(status: u16, body: &Value) -> Fail {
    match body["error"].as_str() {
        _ if status == 429 => Fail::Denied("limit".into(), String::new()),
        Some(message) if (400..500).contains(&status) => {
            let code = body["code"].as_str().unwrap_or(if status == 401 { "auth" } else { "" });
            Fail::Denied(code.into(), message.into())
        }
        _ => Fail::Offline,
    }
}

async fn send(req: reqwest::RequestBuilder) -> Result<Value, Fail> {
    let r = req.send().await.map_err(|_| Fail::Offline)?;
    let status = r.status();
    let body: Value = r.json().await.unwrap_or_default();
    if status.is_success() { Ok(body) } else { Err(denied(status.as_u16(), &body)) }
}

/// Potwierdza token. Koniec dostępu oznacza tylko 401; limit zapytań i inne błędy nic nie mówią.
async fn check(s: &Saved) -> Result<Saved, Fail> {
    let req = client()?.get(format!("{BASE}/me")).bearer_auth(&s.token).header("X-App", APP).header("X-App-Version", env!("CARGO_PKG_VERSION"));
    let r = req.send().await.map_err(|_| Fail::Offline)?;
    let status = r.status().as_u16();
    let body: Value = r.json().await.unwrap_or_default();
    match (status, body["user"]["email"].as_str()) {
        (200, Some(email)) => Ok(Saved { email: email.into(), token: s.token.clone(), checked_at: now_ms() }),
        (401, _) => Err(denied(401, &body)),
        _ => Err(Fail::Offline),
    }
}

/// Czy aplikacja wymaga dostępu (wyłącznik w panelu na redzikowski.com).
async fn required() -> Result<bool, Fail> {
    send(client()?.get(format!("{BASE}/policy?app={APP}"))).await?["donationware"].as_bool().ok_or(Fail::Offline)
}

fn state(name: &str, reason: Option<&Fail>) -> Value {
    let email = memory().saved.as_ref().map(|s| s.email.clone()).unwrap_or_default();
    let mut v = reason.map_or_else(|| json!({ "code": "", "message": "" }), Fail::json);
    v["state"] = name.into();
    v["email"] = email.into();
    v
}

/// Stan od razu po starcie, bez pytania serwera.
#[tauri::command]
pub fn access_state() -> Value {
    state(if UNLOCKED.load(Ordering::Relaxed) { "open" } else { "checking" }, None)
}

/// Pyta serwer: „open”, „locked” (z przyczyną) albo „offline”.
#[tauri::command]
pub async fn access_check() -> Value {
    let mut reason = None;
    loop {
        let Some(s) = shared().or_else(|| memory().saved.clone()) else { break };
        match check(&s).await {
            // wylogowano, zanim przyszła odpowiedź
            Ok(s) if memory().rejected.contains(&s.token) => {}
            Ok(s) => {
                accept(s);
                return state("open", None);
            }
            Err(Fail::Offline) => {
                if UNLOCKED.load(Ordering::Relaxed) && s.fresh(now_ms()) {
                    return state("open", None);
                }
                UNLOCKED.store(false, Ordering::Relaxed);
                return state("offline", Some(&Fail::Offline));
            }
            Err(f) => {
                reject(&s.token);
                reason = Some(f);
            }
        }
    }
    match required().await {
        Ok(false) => {
            UNLOCKED.store(true, Ordering::Relaxed);
            state("open", None)
        }
        Ok(true) => {
            UNLOCKED.store(false, Ordering::Relaxed);
            state("locked", reason.as_ref())
        }
        // otwarta bez tokenu, bo wyłącznik w panelu był wyłączony – brak sieci tego nie zmienia
        Err(_) if reason.is_none() && UNLOCKED.load(Ordering::Relaxed) => state("open", None),
        Err(f) => {
            UNLOCKED.store(false, Ordering::Relaxed);
            state("offline", Some(reason.as_ref().unwrap_or(&f)))
        }
    }
}

/// Na ekranie aktywacji: czy inna aplikacja właśnie się zalogowała.
#[tauri::command]
pub fn access_found() -> bool {
    shared().is_some_and(|s| !memory().saved.as_ref().is_some_and(|x| x.token == s.token))
}

/// Wysyła kod na adres wspierającego.
#[tauri::command]
pub async fn access_send(email: String) -> Result<(), Value> {
    let req = client().map_err(|f| f.json())?.post(format!("{BASE}/login")).json(&json!({ "email": email, "app": APP }));
    send(req).await.map(|_| ()).map_err(|f| f.json())
}

/// Zamienia kod z maila na dostęp i zapisuje go dla wszystkich czterech aplikacji.
#[tauri::command]
pub async fn access_verify(email: String, code: String) -> Result<Value, Value> {
    let device = std::env::var("COMPUTERNAME").unwrap_or_default();
    let body = json!({ "email": email, "code": code, "device": device, "app": APP, "appVersion": env!("CARGO_PKG_VERSION") });
    let v = send(client().map_err(|f| f.json())?.post(format!("{BASE}/verify")).json(&body)).await.map_err(|f| f.json())?;
    let token = v["token"].as_str().filter(|t| !t.is_empty()).ok_or_else(|| Fail::Offline.json())?;
    accept(Saved { email: v["user"]["email"].as_str().unwrap_or(&email).into(), token: token.into(), checked_at: now_ms() });
    Ok(state("open", None))
}

/// Wylogowuje ten komputer – także z pozostałych trzech aplikacji.
#[tauri::command]
pub async fn access_sign_out() {
    UNLOCKED.store(false, Ordering::Relaxed);
    let saved = memory().saved.clone();
    let Some(s) = saved else { return };
    reject(&s.token);
    if let Ok(c) = client() {
        let _ = c.post(format!("{BASE}/logout")).bearer_auth(&s.token).json(&json!({})).send().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_format_is_the_same_as_in_other_apps() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("Redzikowski").join("msfs-access.json");
        let s = Saved { email: "a@b.pl".into(), token: "x".into(), checked_at: 5 };
        write(&f, &s).unwrap();
        let v: Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        assert_eq!(v, json!({ "email": "a@b.pl", "token": "x", "checkedAt": 5 }));
        assert_eq!(read(&f), Some(s));
        std::fs::write(&f, r#"{"email":"a@b.pl","token":""}"#).unwrap();
        assert_eq!(read(&f), None);
    }

    #[test]
    fn offline_grace() {
        let day = 24 * 3600 * 1000;
        let now = 1000 * day;
        let at = |checked_at| Saved { email: String::new(), token: "x".into(), checked_at }.fresh(now);
        assert!(at(now) && at(now - 29 * day));
        assert!(!at(now - 30 * day) && !at(0) && !at(now + 2 * day));
    }

    #[test]
    fn only_our_server_can_refuse() {
        assert!(matches!(denied(401, &json!({})), Fail::Offline));
        assert!(matches!(denied(503, &json!({ "error": "x" })), Fail::Offline));
        assert!(matches!(denied(401, &json!({ "error": "x" })), Fail::Denied(c, _) if c == "auth"));
        assert!(matches!(denied(403, &json!({ "error": "x", "code": "not-supporter" })), Fail::Denied(c, _) if c == "not-supporter"));
    }

    #[test]
    fn locked_app_runs_only_listed_commands() {
        assert!(allows("access_verify") && allows("check_update") && allows("get_settings"));
        assert!(!allows("start_job"));
    }
}
