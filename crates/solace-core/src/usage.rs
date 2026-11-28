//! Rate-limit and token usage, parsed from what Claude Code's status line and Codex's session logs
//! already record. Pure: callers do the IO.

use std::ops::{Add, AddAssign};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub window_minutes: u32,
    pub used_percent: f64,
    /// Unix seconds.
    pub resets_at: Option<u64>,
    /// Names a window when its length does not (Antigravity's quota buckets).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUsage {
    pub limits: Vec<Limit>,
    pub plan: Option<String>,
    /// Unix milliseconds of the last report.
    pub updated_at: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeSession {
    pub model: Option<String>,
    pub cost_usd: Option<f64>,
    pub context: Option<ContextUse>,
}

/// How much of a model's context window a session holds right now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextUse {
    pub used: u64,
    pub limit: Option<u64>,
    pub model: Option<String>,
}

impl ContextUse {
    pub fn percent(&self) -> Option<f64> {
        let limit = self.limit.filter(|l| *l > 0)?;
        Some(self.used as f64 / limit as f64 * 100.0)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_creation: u64,
    pub cache_read: u64,
}

impl Add for Tokens {
    type Output = Tokens;
    fn add(self, o: Tokens) -> Tokens {
        Tokens {
            input: self.input + o.input,
            output: self.output + o.output,
            cache_creation: self.cache_creation + o.cache_creation,
            cache_read: self.cache_read + o.cache_read,
        }
    }
}

impl Tokens {
    /// Field-wise maximum.
    pub fn max(self, o: Tokens) -> Tokens {
        Tokens {
            input: self.input.max(o.input),
            output: self.output.max(o.output),
            cache_creation: self.cache_creation.max(o.cache_creation),
            cache_read: self.cache_read.max(o.cache_read),
        }
    }
}

impl AddAssign for Tokens {
    fn add_assign(&mut self, o: Tokens) {
        *self = *self + o;
    }
}

/// Unix seconds from a JSON number (integer or float) or a numeric string.
fn secs(v: Option<&Value>) -> Option<u64> {
    let v = v?;
    let f = v
        .as_u64()
        .map(|n| n as f64)
        .or_else(|| v.as_f64())
        .or_else(|| v.as_str()?.trim().parse().ok())?;
    (f.is_finite() && f >= 0.0).then_some(f as u64)
}

/// A JSON number or a numeric string.
fn num(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    let f = v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())?;
    f.is_finite().then_some(f)
}

fn percent(used: f64) -> f64 {
    used.clamp(0.0, 100.0)
}

fn claude_window(status: &Value, key: &str, minutes: u32) -> Option<Limit> {
    let w = status.get("rate_limits")?.get(key)?;
    Some(Limit {
        window_minutes: minutes,
        used_percent: w.get("used_percentage")?.as_f64()?,
        resets_at: secs(w.get("resets_at")),
        label: None,
    })
}

/// From the JSON Claude Code pipes to its status line. Limits are `None` when `rate_limits` is
/// absent (API-key users, or before the first response).
pub fn parse_claude_status(status: &Value) -> (Option<Vec<Limit>>, ClaudeSession) {
    let limits = status.get("rate_limits").map(|_| {
        [("five_hour", 300), ("seven_day", 10080)]
            .into_iter()
            .filter_map(|(key, minutes)| claude_window(status, key, minutes))
            .collect::<Vec<_>>()
    });
    let limits = limits.filter(|l| !l.is_empty());
    let session = ClaudeSession {
        model: status
            .pointer("/model/display_name")
            .and_then(Value::as_str)
            .map(str::to_string),
        cost_usd: status
            .pointer("/cost/total_cost_usd")
            .and_then(Value::as_f64),
        context: claude_context(status),
    };
    (limits, session)
}

/// Claude reports the percentage itself (the cumulative `total_input_tokens` would overstate it);
/// without it, the last request's token counts stand in. `current_usage` null or all zeros means
/// unknown: Claude sends that before the first response and after `/compact` until the next one,
/// with a stale or zero percentage beside it.
fn claude_context(status: &Value) -> Option<ContextUse> {
    let ctx = status.get("context_window")?;
    let limit = ctx.get("context_window_size")?.as_u64()?;
    let current = ctx.get("current_usage").map(|cur| {
        let n = |k: &str| cur.get(k).and_then(Value::as_u64).unwrap_or(0);
        n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens")
    });
    if current == Some(0) {
        return None;
    }
    let used = match ctx.get("used_percentage").and_then(Value::as_f64) {
        Some(p) => (p / 100.0 * limit as f64).round() as u64,
        None => current?,
    };
    Some(ContextUse {
        used,
        limit: Some(limit),
        model: None,
    })
}

/// The session an agent's status line describes. Antigravity sends the same `context_window` and
/// `model` as Claude Code; Kimi Code sends its own camelCase snapshot.
pub fn parse_agent_status(agent: &str, status: &Value) -> ClaudeSession {
    if agent != "kimi" {
        return parse_claude_status(status).1;
    }
    let n = |k: &str| status.get(k).and_then(Value::as_u64);
    let context = match (n("contextTokens"), n("maxContextTokens")) {
        (Some(used), limit) if used > 0 => Some(ContextUse {
            used,
            limit: limit.filter(|l| *l > 0),
            model: None,
        }),
        _ => None,
    };
    ClaudeSession {
        model: status
            .get("model")
            .and_then(Value::as_str)
            .map(str::to_string),
        cost_usd: None,
        context,
    }
}

/// A Codex `token_count` event carrying `info`: the last request's input is the context held.
pub fn parse_codex_context(line: &str) -> Option<ContextUse> {
    if !line.contains("token_count") {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    let payload = v.get("payload")?;
    if payload.get("type")?.as_str()? != "token_count" {
        return None;
    }
    let info = payload.get("info").filter(|i| i.is_object())?;
    Some(ContextUse {
        used: info.pointer("/last_token_usage/input_tokens")?.as_u64()?,
        limit: info.get("model_context_window").and_then(Value::as_u64),
        model: None,
    })
}

/// (cwd, model) from a Codex `session_meta` or `turn_context` line.
pub fn parse_codex_meta(line: &str) -> Option<(Option<String>, Option<String>)> {
    if !(line.contains("session_meta") || line.contains("turn_context")) {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    if !matches!(v.get("type")?.as_str()?, "session_meta" | "turn_context") {
        return None;
    }
    let p = v.get("payload")?;
    let s = |k: &str| p.get(k).and_then(Value::as_str).map(str::to_string);
    Some((s("cwd"), s("model")))
}

/// A Codex `token_count` event with at least one rate-limit window. Windows are identified by
/// their length, never by position: free plans report a 30-day window as the primary one.
pub fn parse_codex_line(line: &str) -> Option<(Vec<Limit>, Option<String>)> {
    if !line.contains("token_count") {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    let payload = v.get("payload")?;
    if payload.get("type")?.as_str()? != "token_count" {
        return None;
    }
    let rl = payload.get("rate_limits")?;
    let stamp = v
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(iso_to_unix);
    let mut limits: Vec<Limit> = ["primary", "secondary"]
        .into_iter()
        .filter_map(|key| {
            let w = rl.get(key).filter(|w| w.is_object())?;
            let resets_at = secs(w.get("resets_at"))
                .or_else(|| Some(stamp? + secs(w.get("resets_in_seconds"))?));
            Some(Limit {
                window_minutes: w.get("window_minutes")?.as_u64()? as u32,
                used_percent: w.get("used_percent")?.as_f64()?,
                resets_at,
                label: None,
            })
        })
        .collect();
    if limits.is_empty() {
        return None;
    }
    limits.sort_by_key(|l| l.window_minutes);
    let plan = rl
        .get("plan_type")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some((limits, plan))
}

/// Antigravity's status line `quota`: one bucket per model family, each with what is left. Only
/// the quota is read from the payload, never the account fields beside it.
pub fn parse_antigravity_quota(status: &Value, now: u64) -> Option<Vec<Limit>> {
    let limits: Vec<Limit> = status
        .get("quota")?
        .as_object()?
        .iter()
        .filter_map(|(id, b)| {
            if b.get("disabled").and_then(Value::as_bool) == Some(true) {
                return None;
            }
            let left = num(b.get("remaining_fraction"))?;
            let resets_at = match b.get("reset_time") {
                Some(Value::String(s)) if iso_to_unix(s).is_some() => iso_to_unix(s),
                Some(t) => secs(Some(t)).map(|n| if n > 100_000_000_000 { n / 1000 } else { n }),
                None => None,
            }
            // Rounded to the minute: a countdown recomputed on every report would otherwise
            // shift by a second each time and wake the UI for nothing.
            .or_else(|| Some((now + secs(b.get("reset_in_seconds"))? + 30) / 60 * 60));
            let id_lc = id.to_lowercase();
            // shortcut: window guessed from the bucket id, 0 when it names none; upgrade once
            // Antigravity documents a window field.
            let window_minutes = if ["5h", "five", "hour"].iter().any(|k| id_lc.contains(k)) {
                300
            } else if ["week", "7d"].iter().any(|k| id_lc.contains(k)) {
                10080
            } else {
                0
            };
            Some(Limit {
                window_minutes,
                used_percent: percent((1.0 - left) * 100.0),
                resets_at,
                label: Some(id.clone()),
            })
        })
        .collect();
    (!limits.is_empty()).then_some(limits)
}

fn kimi_detail(d: &Value, window_minutes: u32) -> Option<Limit> {
    let limit = num(d.get("limit")).filter(|l| *l > 0.0)?;
    let used = num(d.get("used")).or_else(|| Some(limit - num(d.get("remaining"))?))?;
    let reset = d.get("resetTime").or_else(|| d.get("resetAt"));
    Some(Limit {
        window_minutes,
        used_percent: percent(used / limit * 100.0),
        resets_at: reset.and_then(Value::as_str).and_then(iso_to_unix),
        label: None,
    })
}

fn kimi_window_minutes(w: &Value) -> Option<u32> {
    let n = num(w.get("duration"))?;
    let unit = w.get("timeUnit").and_then(Value::as_str)?.to_uppercase();
    let minutes = if unit.contains("MINUTE") {
        n
    } else if unit.contains("HOUR") {
        n * 60.0
    } else if unit.contains("DAY") {
        n * 1440.0
    } else if unit.contains("SECOND") {
        n / 60.0
    } else {
        n
    };
    Some(minutes.round() as u32)
}

/// The `/coding/v1/usages` response: the top-level `usage` is weekly, `limits` hold rolling
/// windows (the one nearest 5 h is the session), `usages.limit_month_total` the monthly pool.
pub fn parse_kimi_usages(v: &Value) -> Option<Vec<Limit>> {
    let mut limits = Vec::new();
    let mut session: Option<Limit> = None;
    for l in v
        .get("limits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let minutes = l.get("window").and_then(kimi_window_minutes).unwrap_or(300);
        let Some(mapped) = l.get("detail").and_then(|d| kimi_detail(d, minutes)) else {
            continue;
        };
        if session
            .as_ref()
            .is_none_or(|s| minutes.abs_diff(300) < s.window_minutes.abs_diff(300))
        {
            session = Some(mapped);
        }
    }
    limits.extend(session);
    limits.extend(v.get("usage").and_then(|d| kimi_detail(d, 10080)));
    if let Some(m) = v.pointer("/usages/limit_month_total")
        && let Some(ratio) = num(m.get("used_ratio"))
    {
        limits.push(Limit {
            window_minutes: 43200,
            used_percent: percent(ratio * 100.0),
            resets_at: m
                .get("reset_time")
                .and_then(Value::as_str)
                .and_then(iso_to_unix),
            label: None,
        });
    }
    limits.sort_by_key(|l| l.window_minutes);
    (!limits.is_empty()).then_some(limits)
}

/// OpenCode Go's `/zen/go/v1/usage`: rolling (5 h), weekly and monthly meters, each a percent.
pub fn parse_opencode_go(v: &Value) -> Option<Vec<Limit>> {
    let usage = v.get("usage")?;
    let limits: Vec<Limit> = [("rolling", 300), ("weekly", 10080), ("monthly", 43200)]
        .into_iter()
        .filter_map(|(key, window_minutes)| {
            let m = usage.get(key)?;
            Some(Limit {
                window_minutes,
                used_percent: percent(num(m.get("percent"))?),
                resets_at: m
                    .get("resetsAt")
                    .and_then(Value::as_str)
                    .and_then(iso_to_unix),
                label: None,
            })
        })
        .collect();
    (!limits.is_empty()).then_some(limits)
}

/// An assistant message from Claude Code's transcript: (dedupe key, unix seconds, tokens).
pub fn parse_claude_log_line(line: &str) -> Option<(String, u64, Tokens)> {
    if !line.contains("\"usage\"") {
        return None;
    }
    let v: Value = serde_json::from_str(line).ok()?;
    if v.get("type")?.as_str()? != "assistant" {
        return None;
    }
    let msg = v.get("message")?;
    let usage = msg.get("usage")?;
    let n = |k: &str| usage.get(k).and_then(Value::as_u64).unwrap_or(0);
    let id = msg.get("id").and_then(Value::as_str).unwrap_or_default();
    let request = v
        .get("requestId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    // Empty when the line has neither: callers must not merge those with each other.
    let key = if id.is_empty() && request.is_empty() {
        String::new()
    } else {
        format!("{id}:{request}")
    };
    let at = iso_to_unix(v.get("timestamp")?.as_str()?)?;
    let tokens = Tokens {
        input: n("input_tokens"),
        output: n("output_tokens"),
        cache_creation: n("cache_creation_input_tokens"),
        cache_read: n("cache_read_input_tokens"),
    };
    Some((key, at, tokens))
}

/// "YYYY-MM-DDTHH:MM:SS(.fff)Z" to unix seconds.
pub fn iso_to_unix(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, m, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, sec) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Days from civil (Howard Hinnant).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    u64::try_from(days * 86400 + h * 3600 + mi * 60 + sec).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn iso_dates() {
        assert_eq!(iso_to_unix("2026-11-26T20:49:46.869Z"), Some(1795726186));
        assert_eq!(iso_to_unix("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(iso_to_unix("2024-02-29T00:00:00Z"), Some(1709164800));
        assert_eq!(iso_to_unix("garbage"), None);
    }

    #[test]
    fn claude_status_with_and_without_limits() {
        let (limits, s) = parse_claude_status(&json!({
            "model": {"display_name": "Opus"},
            "cost": {"total_cost_usd": 0.42},
            "context_window": {"used_percentage": 12.5},
            "rate_limits": {
                "five_hour": {"used_percentage": 23.5, "resets_at": 1000},
                "seven_day": {"used_percentage": 41.2}
            }
        }));
        let limits = limits.unwrap();
        assert_eq!(limits.len(), 2);
        assert_eq!(limits[0].window_minutes, 300);
        assert_eq!(limits[0].resets_at, Some(1000));
        assert_eq!(limits[1].window_minutes, 10080);
        assert_eq!(limits[1].resets_at, None);
        assert_eq!(s.model.as_deref(), Some("Opus"));
        assert_eq!(s.cost_usd, Some(0.42));
        assert!(s.context.is_none());

        let (limits, s) = parse_claude_status(&json!({"model": {"display_name": "Sonnet"}}));
        assert!(limits.is_none());
        assert_eq!(s.model.as_deref(), Some("Sonnet"));
        assert_eq!(s.cost_usd, None);

        let (limits, _) =
            parse_claude_status(&json!({"rate_limits": {"five_hour": {"used_percentage": 5.0}}}));
        assert_eq!(limits.unwrap().len(), 1);
    }

    #[test]
    fn context_shapes() {
        let (_, s) = parse_claude_status(&json!({"context_window": {
            "used_percentage": 25.0, "context_window_size": 200000, "total_input_tokens": 999999}}));
        let c = s.context.unwrap();
        assert_eq!(
            (c.used, c.limit, c.percent()),
            (50000, Some(200000), Some(25.0))
        );
        let (_, s) = parse_claude_status(&json!({"context_window": {
            "context_window_size": 1000, "current_usage": {"input_tokens": 100, "cache_read_input_tokens": 150}}}));
        assert_eq!(s.context.unwrap().used, 250);
        let kimi = parse_agent_status(
            "kimi",
            &json!({"model": "K3", "contextTokens": 5000, "maxContextTokens": 256000}),
        );
        assert_eq!(kimi.model.as_deref(), Some("K3"));
        assert_eq!(kimi.context.unwrap().limit, Some(256000));
        assert_eq!(
            parse_agent_status("kimi", &json!({"contextTokens": 0})).context,
            None
        );
        let agy = parse_agent_status(
            "antigravity",
            &json!({"model": {"display_name": "Gemini"}, "context_window": {
                "used_percentage": 10, "context_window_size": 1000,
                "current_usage": {"input_tokens": 100}}}),
        );
        assert_eq!(agy.context.unwrap().used, 100);
        // After /compact: no usage until the next response, whatever the percentage says.
        for cur in [
            json!(null),
            json!({"input_tokens": 0, "cache_read_input_tokens": 0}),
        ] {
            let (_, s) = parse_claude_status(&json!({"context_window": {
                "used_percentage": 0, "context_window_size": 1000000, "current_usage": cur}}));
            assert_eq!(s.context, None);
        }

        let tc = r#"{"type":"event_msg","payload":{"type":"token_count","info":{"last_token_usage":{"input_tokens":42000},"model_context_window":258400}}}"#;
        let c = parse_codex_context(tc).unwrap();
        assert_eq!((c.used, c.limit), (42000, Some(258400)));
        let null = r#"{"type":"event_msg","payload":{"type":"token_count","info":null}}"#;
        assert!(parse_codex_context(null).is_none());
        let tcx = r#"{"type":"turn_context","payload":{"cwd":"C:\\a","model":"gpt-5"}}"#;
        assert_eq!(
            parse_codex_meta(tcx),
            Some((Some("C:\\a".into()), Some("gpt-5".into())))
        );
        assert!(parse_codex_meta(tc).is_none());
    }

    #[test]
    fn codex_lines() {
        let line = r#"{"timestamp":"2026-11-26T20:49:46.869Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":12.5,"window_minutes":300,"resets_at":2000.0},"secondary":{"used_percent":3.0,"window_minutes":10080,"resets_in_seconds":"60"},"plan_type":"plus"}}}"#;
        let (limits, plan) = parse_codex_line(line).unwrap();
        assert_eq!(plan.as_deref(), Some("plus"));
        assert_eq!(limits[0].resets_at, Some(2000));
        assert_eq!(limits[1].resets_at, Some(1795726186 + 60));

        let free = r#"{"timestamp":"2026-11-26T20:49:46Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":null,"secondary":{"used_percent":9.0,"window_minutes":43200}}}}"#;
        let (limits, _) = parse_codex_line(free).unwrap();
        assert_eq!(limits.len(), 1);
        assert_eq!(limits[0].window_minutes, 43200);

        let empty = r#"{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":null,"secondary":null}}}"#;
        assert!(parse_codex_line(empty).is_none());
        assert!(
            parse_codex_line(r#"{"type":"event_msg","payload":{"type":"agent_message"}}"#)
                .is_none()
        );
        assert!(parse_codex_line("not json token_count").is_none());
    }

    #[test]
    fn antigravity_quota() {
        let status = json!({
            "email": "someone@example.com",
            "plan_tier": "pro",
            "quota": {
                "gemini-5h": {"remaining_fraction": 0.75, "reset_time": "2026-11-26T20:49:46Z"},
                "weekly-claude": {"remaining_fraction": "0.5", "reset_in_seconds": 60},
                "flash": {"remaining_fraction": 1.0, "reset_time": 2000},
                "off": {"remaining_fraction": 0.1, "disabled": true},
                "no-data": {"remaining_amount": 3}
            }
        });
        let limits = parse_antigravity_quota(&status, 1000).unwrap();
        assert_eq!(limits.len(), 3);
        let by = |l: &str| {
            limits
                .iter()
                .find(|x| x.label.as_deref() == Some(l))
                .unwrap()
        };
        assert_eq!(
            (by("gemini-5h").window_minutes, by("gemini-5h").used_percent),
            (300, 25.0)
        );
        assert_eq!(by("gemini-5h").resets_at, Some(1795726186));
        assert_eq!(
            (
                by("weekly-claude").window_minutes,
                by("weekly-claude").used_percent
            ),
            (10080, 50.0)
        );
        assert_eq!(by("weekly-claude").resets_at, Some(1080));
        assert_eq!(
            (by("flash").window_minutes, by("flash").resets_at),
            (0, Some(2000))
        );
        // Nothing of the account is kept.
        assert!(!format!("{limits:?}").contains("example.com"));
        assert!(parse_antigravity_quota(&json!({"quota": {}}), 0).is_none());
        assert!(parse_antigravity_quota(&json!({}), 0).is_none());
    }

    #[test]
    fn kimi_response() {
        let v = json!({
            "usage": {"limit": "100", "used": "40", "resetTime": "2026-11-26T20:49:46Z"},
            "limits": [
                {"window": {"duration": 1, "timeUnit": "TIME_UNIT_DAY"}, "detail": {"limit": 10, "remaining": 5}},
                {"window": {"duration": 300, "timeUnit": "TIME_UNIT_MINUTE"}, "detail": {"limit": 20, "remaining": 15}}
            ],
            "usages": {"limit_month_total": {"used_ratio": "0.25"}}
        });
        let limits = parse_kimi_usages(&v).unwrap();
        let shape: Vec<_> = limits
            .iter()
            .map(|l| (l.window_minutes, l.used_percent))
            .collect();
        assert_eq!(shape, [(300, 25.0), (10080, 40.0), (43200, 25.0)]);
        assert_eq!(limits[1].resets_at, Some(1795726186));
        assert!(parse_kimi_usages(&json!({"usage": {"limit": 0}})).is_none());
    }

    #[test]
    fn opencode_go_response() {
        let v = json!({"usage": {
            "rolling": {"status": "ok", "percent": 12.5, "resetsAt": "2026-11-26T20:49:46.869Z"},
            "weekly": {"percent": 130},
            "monthly": {"status": "ok"}
        }});
        let limits = parse_opencode_go(&v).unwrap();
        assert_eq!(limits.len(), 2);
        assert_eq!(
            (limits[0].window_minutes, limits[0].used_percent),
            (300, 12.5)
        );
        assert_eq!(limits[0].resets_at, Some(1795726186));
        assert_eq!(limits[1].used_percent, 100.0);
        assert!(parse_opencode_go(&json!({"error": "x"})).is_none());
    }

    #[test]
    fn claude_log_lines() {
        let line = r#"{"type":"assistant","requestId":"req1","timestamp":"2026-11-26T20:49:46.869Z","message":{"id":"msg1","usage":{"input_tokens":3,"output_tokens":4,"cache_creation_input_tokens":5,"cache_read_input_tokens":6}}}"#;
        let (key, at, t) = parse_claude_log_line(line).unwrap();
        assert_eq!(key, "msg1:req1");
        assert_eq!(at, 1795726186);
        assert_eq!(
            t,
            Tokens {
                input: 3,
                output: 4,
                cache_creation: 5,
                cache_read: 6
            }
        );
        assert!(parse_claude_log_line(r#"{"type":"user","message":{"usage":{}}}"#).is_none());
        assert!(
            parse_claude_log_line(r#"{"type":"assistant","message":{"content":"x"}}"#).is_none()
        );
        assert!(parse_claude_log_line("{").is_none());
    }
}
