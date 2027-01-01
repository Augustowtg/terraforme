//! Limites de uso do Antigravity: as cotas que o
//! `agy -p=/usage --output-format json` informa, sem chamar o modelo.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::engine::agent::adapters::antigravity::catalog::slash;
use crate::engine::agent::{Usage, UsageWindow};
use crate::engine::auth::agy_login::Agy;

/// Por quanto tempo uma resposta do `/usage` vale: a aba Consumo e a barra
/// pedem juntas.
const FRESH: Duration = Duration::from_secs(50);
/// Por quanto tempo um erro do `/usage` (ex.: sem login) vale, para a tela
/// não rodar o `agy` toda hora enquanto ele falha.
const FRESH_ERROR: Duration = Duration::from_secs(30);

/// O consumo: uma cota por grupo de modelos. A resposta (certa ou de erro)
/// de cada conta é reaproveitada por [`FRESH`] ou [`FRESH_ERROR`], porque
/// cada `agy` leva uns 7 s e a aba Consumo e a barra pedem juntas, a cada
/// minuto.
pub fn load(agy: Agy) -> Receiver<Result<Usage, String>> {
    static CACHE: Mutex<BTreeMap<Option<PathBuf>, (Instant, Result<Usage, String>)>> =
        Mutex::new(BTreeMap::new());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // O trinco fica preso durante a consulta: o segundo pedido espera o
        // primeiro e já acha a resposta no cache, em vez de rodar outro `agy`.
        let mut cache = CACHE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((at, result)) = cache.get(&agy.dir) {
            let fresh = if result.is_ok() { FRESH } else { FRESH_ERROR };
            if at.elapsed() < fresh {
                let _ = tx.send(result.clone());
                return;
            }
        }
        let result = slash(&agy, "/usage").and_then(|json| parse_usage(&json));
        cache.insert(agy.dir, (Instant::now(), result.clone()));
        let _ = tx.send(result);
    });
    rx
}

/// Uma janela por cota (`groups[].buckets[]`): o nome do grupo de modelos,
/// o que resta (`remaining_fraction`) e quando zera (`reset_time`). O `agy`
/// só tem cotas semanais: nenhuma é a da sessão, então a barra de consumo do
/// chat não aparece.
fn parse_usage(json: &Value) -> Result<Usage, String> {
    let groups = json["command"]["data"]["groups"]
        .as_array()
        .ok_or("o agy não informou as cotas")?;
    let windows = groups
        .iter()
        .flat_map(|group| {
            let name = group["name"].as_str().unwrap_or("Modelos").to_string();
            let buckets = group["buckets"].as_array().cloned().unwrap_or_default();
            let several = buckets.len() > 1;
            buckets.into_iter().map(move |bucket| {
                let remaining = bucket["remaining_fraction"].as_f64().unwrap_or(1.0);
                let window = window_label(bucket["window"].as_str().unwrap_or_default());
                let label = match (several, bucket["name"].as_str()) {
                    (true, Some(bucket)) => format!("{name} · {bucket}"),
                    _ => format!("{name}{window}"),
                };
                UsageWindow {
                    label,
                    percent: ((1.0 - remaining) * 100.0).clamp(0.0, 100.0),
                    resets_at: bucket["reset_time"]
                        .as_str()
                        .and_then(|time| time.parse::<jiff::Timestamp>().ok())
                        .map(|time| time.as_second()),
                    detail: None,
                    session: false,
                }
            })
        })
        .collect();
    Ok(Usage {
        plan: None,
        windows,
    })
}

fn window_label(window: &str) -> &'static str {
    match window {
        "weekly" => " (semanal)",
        "daily" => " (diária)",
        "monthly" => " (mensal)",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_has_one_window_per_quota() {
        let json = serde_json::json!({"status":"SUCCESS","command":{"name":"usage","data":{"groups":[
            {"name":"Gemini Models","buckets":[{"id":"gemini-weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":0.75,"reset_time":"2026-11-04T04:19:16Z"}]},
            {"name":"Claude and GPT models","buckets":[{"id":"3p-weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":1,"reset_time":"2026-11-04T04:29:09Z"}]}
        ]}}});
        let usage = parse_usage(&json).unwrap();
        assert_eq!(usage.windows.len(), 2);
        assert_eq!(usage.windows[0].label, "Gemini Models (semanal)");
        assert_eq!(usage.windows[0].percent, 25.0);
        assert_eq!(usage.windows[0].resets_at, Some(1_793_765_956));
        assert_eq!(usage.windows[1].percent, 0.0);
        // Só cotas semanais: a barra do chat não tem janela de sessão.
        assert!(usage.session().is_none());
    }

    #[test]
    fn usage_without_groups_is_an_error() {
        assert!(parse_usage(&serde_json::json!({"status":"SUCCESS"})).is_err());
    }
}
