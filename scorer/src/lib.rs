use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct Assessment {
    score: u8,
    guesses: String,
    slow_hash: String,
    fast_hash: String,
    warning: Option<String>,
    suggestions: Vec<String>,
}

#[wasm_bindgen]
pub fn assess(password: &str) -> Result<String, JsError> {
    let result = zxcvbn::zxcvbn(password, &[]);
    let times = result.crack_times();
    let feedback = result.feedback();

    Ok(serde_json::to_string(&Assessment {
        score: result.score().into(),
        guesses: result.guesses().to_string(),
        slow_hash: times.offline_slow_hashing_1e4_per_second().to_string(),
        fast_hash: times.offline_fast_hashing_1e10_per_second().to_string(),
        warning: feedback
            .and_then(|value| value.warning())
            .map(|value| value.to_string()),
        suggestions: feedback
            .map(|value| {
                value
                    .suggestions()
                    .iter()
                    .map(ToString::to_string)
                    .collect()
            })
            .unwrap_or_default(),
    })?)
}
