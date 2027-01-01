//! O token OAuth da conta do Claude, renovado só pelo terra.
//!
//! O token dura 8 h e cada `claude` renova o seu quando faltam 5 min. Com
//! vários abertos (o chat, o catálogo, os bots do Teams, o hub), cada um
//! renovava e regravava o `.credentials.json`; no Windows a troca do arquivo
//! falha com ele aberto noutro processo, o token novo se perdia, e o servidor,
//! que já tinha trocado o refresh token, derrubava o login.
//!
//! Agora o terra renova o token quando falta menos de 1 h, uma vez por conta
//! (sob a trava dele e a do próprio Claude), e passa o token aos `claude` que
//! abre por `CLAUDE_CODE_OAUTH_TOKEN`: eles não renovam nem gravam nada.

use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

/// A variável com que o `claude` usa o token dado, sem renovar nem gravar.
pub const ENV: &str = "CLAUDE_CODE_OAUTH_TOKEN";
pub const CREDENTIALS: &str = ".credentials.json";
/// A trava do terra, na pasta da conta: uma renovação por vez, entre janelas.
const TERRA_LOCK: &str = ".terra-refresh.lock";
/// A trava do `claude` (uma pasta, criada enquanto ele renova).
const CLAUDE_LOCK: &str = ".oauth_refresh.lock";
/// Sem atualização há mais que isso, a trava do `claude` é de um processo
/// que morreu (ele a toca a cada 5 s).
const CLAUDE_LOCK_STALE: Duration = Duration::from_secs(60);
const CLAUDE_LOCK_WAIT: Duration = Duration::from_secs(30);
const TOKEN_URL: &str = "https://platform.claude.com/v1/oauth/token";
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";
/// O terra renova com menos que isso de validade, antes de qualquer `claude`.
const RENEW_BEFORE_MS: u64 = 60 * 60 * 1000;
/// O `claude` renova com menos que isso: um token assim não vai pela variável.
const CLAUDE_MARGIN_MS: u64 = 5 * 60 * 1000;
/// Segundos até desistir da renovação.
const TIMEOUT: &str = "30";
/// Depois de uma renovação recusada (ex.: HTTP 429), o terra não chama o
/// endpoint de novo antes disso; perto de vencer, fica o `claude auth status`.
const RETRY_AFTER: Duration = Duration::from_secs(10 * 60);

/// Quando a renovação de cada conta falhou pela última vez.
static FAILED: Mutex<Option<HashMap<PathBuf, Instant>>> = Mutex::new(None);

/// O token e o plano da conta.
pub struct Credentials {
    pub token: String,
    pub plan: Option<String>,
    /// Quando o token vence, em ms desde 1970; `None` se não vence.
    pub expires_at: Option<u64>,
    /// Tem o refresh token: vencido, o terra ainda renova.
    pub refreshable: bool,
}

impl Credentials {
    /// Vence nos próximos `ms` milissegundos (ou já venceu).
    pub fn expires_within(&self, ms: u64) -> bool {
        self.expires_at.is_some_and(|at| at <= now_ms() + ms)
    }
}

/// O token da conta, renovado se falta menos de 1 h, para ir ao `claude` por
/// [`ENV`]. `fallback` é o `claude auth status` da conta, que renova o token
/// do jeito do Claude se a renovação do terra falhar. `None` sem login ou com
/// o token perto de vencer: aí o `claude` cuida dele, como antes.
pub fn fresh(config_dir: &Path, fallback: Command) -> Option<String> {
    fresh_with(config_dir, fallback, post)
}

fn fresh_with(
    config_dir: &Path,
    mut fallback: Command,
    post: impl Fn(&str) -> Result<String, String>,
) -> Option<String> {
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(config_dir.join(TERRA_LOCK));
    // Sem a trava (pasta só de leitura), renova assim mesmo.
    let _guard = lock.as_ref().map(|file| file.lock());
    let expiring = |ms| read(config_dir).is_ok_and(|c| c.expires_within(ms));
    if expiring(RENEW_BEFORE_MS) {
        // Quem esperou a trava acha o token já renovado e não chama de novo.
        let renewed = if failed_recently(config_dir) {
            Err("a última renovação falhou há pouco".to_string())
        } else {
            let renewed = with_claude_lock(config_dir, || {
                if expiring(RENEW_BEFORE_MS) {
                    renew(config_dir, &post)
                } else {
                    Ok(())
                }
            })
            .and_then(|result| result);
            if renewed.is_err() {
                failed_now(config_dir);
            }
            renewed
        };
        if renewed.is_err() && expiring(CLAUDE_MARGIN_MS) {
            let _ = fallback
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
    read(config_dir)
        .ok()
        .filter(|c| !c.expires_within(CLAUDE_MARGIN_MS))
        .map(|c| c.token)
}

fn failed_recently(config_dir: &Path) -> bool {
    let failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
    failed
        .as_ref()
        .and_then(|map| map.get(config_dir))
        .is_some_and(|at| at.elapsed() < RETRY_AFTER)
}

fn failed_now(config_dir: &Path) {
    let mut failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
    failed
        .get_or_insert_with(HashMap::new)
        .insert(config_dir.to_path_buf(), Instant::now());
}

/// Roda `f` com a trava do `claude`, para não renovar junto com um `claude`
/// de fora do terra. Ocupada por mais de [`CLAUDE_LOCK_WAIT`], desiste.
fn with_claude_lock<T>(config_dir: &Path, f: impl FnOnce() -> T) -> Result<T, String> {
    let lock = config_dir.join(CLAUDE_LOCK);
    let deadline = Instant::now() + CLAUDE_LOCK_WAIT;
    loop {
        match fs::create_dir(&lock) {
            Ok(()) => break,
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                if Instant::now() > deadline {
                    return Err("outro claude está renovando o token".to_string());
                }
                let stale = fs::metadata(&lock)
                    .and_then(|m| m.modified())
                    .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > CLAUDE_LOCK_STALE));
                if stale {
                    let _ = fs::remove_dir(&lock);
                } else {
                    thread::sleep(Duration::from_millis(250));
                }
            }
            // Sem poder criar a trava (pasta só de leitura), renova assim mesmo.
            Err(_) => return Ok(f()),
        }
    }
    let out = f();
    let _ = fs::remove_dir(&lock);
    Ok(out)
}

/// Troca o refresh token por um token novo e grava os dois.
fn renew(config_dir: &Path, post: &impl Fn(&str) -> Result<String, String>) -> Result<(), String> {
    let path = config_dir.join(CREDENTIALS);
    let mut json: Value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .ok_or("credenciais do Claude ilegíveis")?;
    let oauth = &json["claudeAiOauth"];
    let refresh = oauth["refreshToken"]
        .as_str()
        .filter(|t| !t.is_empty())
        .ok_or("a conta não tem refresh token")?;
    let mut body = json!({
        "grant_type": "refresh_token",
        "refresh_token": refresh,
        "client_id": CLIENT_ID,
    });
    let scopes: Vec<&str> = oauth["scopes"]
        .as_array()
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if !scopes.is_empty() {
        body["scope"] = scopes.join(" ").into();
    }
    let reply: Value = serde_json::from_str(&post(&body.to_string())?)
        .map_err(|_| "resposta inválida da renovação do token".to_string())?;
    let access = reply["access_token"]
        .as_str()
        .filter(|t| !t.is_empty())
        .ok_or("a renovação não trouxe o token")?;
    let oauth = &mut json["claudeAiOauth"];
    oauth["accessToken"] = access.into();
    if let Some(refresh) = reply["refresh_token"].as_str() {
        oauth["refreshToken"] = refresh.into();
    }
    if let Some(secs) = reply["expires_in"].as_u64() {
        oauth["expiresAt"] = (now_ms() + secs * 1000).into();
    }
    if let Some(scope) = reply["scope"].as_str() {
        oauth["scopes"] = scope.split_whitespace().collect::<Vec<_>>().into();
    }
    save(&path, &json.to_string()).map_err(|err| format!("{}: {err}", path.display()))
}

/// Grava num temporário e troca pelo arquivo. No Windows a troca falha
/// enquanto outro processo lê o arquivo: tenta de novo e, por fim, grava por
/// cima, para o token novo (o refresh token velho já não vale) não se perder.
fn save(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("json.terra.tmp");
    write_private(&tmp, text)?;
    for _ in 0..10 {
        if fs::rename(&tmp, path).is_ok() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    let _ = fs::remove_file(&tmp);
    let mut last = Ok(());
    for _ in 0..10 {
        last = fs::write(path, text);
        if last.is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    last
}

/// As credenciais só para o dono, como o `claude` as grava.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// A renovação pelo `curl`, com o corpo (o refresh token) pelo stdin, fora
/// da linha de comando.
fn post(body: &str) -> Result<String, String> {
    let mut child = Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            TIMEOUT,
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            "-w",
            "\n%{http_code}",
            TOKEN_URL,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("não foi possível iniciar o curl: {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(body.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|err| format!("o curl falhou: {err}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    match stdout.rsplit_once('\n') {
        Some((body, "200")) => Ok(body.to_string()),
        Some((_, status)) => Err(format!("a renovação do token respondeu HTTP {status}")),
        None => Err("sem resposta da renovação do token".to_string()),
    }
}

pub fn read(config_dir: &Path) -> Result<Credentials, String> {
    let path = config_dir.join(CREDENTIALS);
    let json: Value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .ok_or_else(|| {
            format!(
                "credenciais do Claude não encontradas em {}",
                path.display()
            )
        })?;
    let oauth = &json["claudeAiOauth"];
    let token = oauth["accessToken"]
        .as_str()
        .filter(|t| !t.is_empty())
        .ok_or("a conta não tem login do Claude (claude.ai)")?;
    Ok(Credentials {
        token: token.to_string(),
        plan: oauth["subscriptionType"].as_str().map(capitalize),
        expires_at: oauth["expiresAt"].as_u64(),
        refreshable: oauth["refreshToken"]
            .as_str()
            .is_some_and(|t| !t.is_empty()),
    })
}

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Um `claude auth status` que não deve rodar.
    fn no_fallback() -> Command {
        Command::new("terra-fallback-inexistente")
    }

    #[test]
    fn renews_once_with_less_than_an_hour_left_and_saves_the_new_token() {
        let dir = tempfile::tempdir().unwrap();
        let half_hour = now_ms() + 30 * 60 * 1000;
        fs::write(
            dir.path().join(CREDENTIALS),
            format!(
                r#"{{"claudeAiOauth":{{"accessToken":"velho","refreshToken":"r1","expiresAt":{half_hour},"subscriptionType":"max"}}}}"#
            ),
        )
        .unwrap();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let threads: Vec<_> =
            (0..3)
                .map(|_| {
                    let (dir, calls) = (dir.path().to_path_buf(), Arc::clone(&calls));
                    thread::spawn(move || {
                        fresh_with(&dir, no_fallback(), |body| {
                            calls.lock().unwrap().push(body.to_string());
                            thread::sleep(Duration::from_millis(200));
                            Ok(r#"{"access_token":"novo","refresh_token":"r2","expires_in":28800}"#
                            .to_string())
                        })
                    })
                })
                .collect();
        for thread in threads {
            assert_eq!(thread.join().unwrap().as_deref(), Some("novo"));
        }
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert!(calls[0].contains(r#""refresh_token":"r1""#));
        let saved: Value =
            serde_json::from_str(&fs::read_to_string(dir.path().join(CREDENTIALS)).unwrap())
                .unwrap();
        assert_eq!(saved["claudeAiOauth"]["refreshToken"], "r2");
        assert_eq!(saved["claudeAiOauth"]["subscriptionType"], "max");
        assert!(!dir.path().join(CLAUDE_LOCK).exists());
    }
}
