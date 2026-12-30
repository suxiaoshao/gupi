use super::activity::RunOutcome;
use super::activity::run_outcome;
use super::*;
use fluent_bundle::FluentArgs;
use gupi_settings::i18n::t_with_args;
use serde_json::Value;
use time::OffsetDateTime;
use time::UtcOffset;

pub(in crate::home) fn process_title(
    messages: &[DisplayMessage],
    active: bool,
    started_at: Option<i64>,
    cx: &App,
) -> String {
    let elapsed = elapsed_ms(messages, started_at, active, now_ms());
    let mut args = FluentArgs::new();
    args.set("duration", elapsed.map(duration_label).unwrap_or_default());
    t_with_args(cx, process_title_key(messages, active), &args)
        .trim()
        .to_owned()
}

fn process_title_key(messages: &[DisplayMessage], active: bool) -> &'static str {
    if active {
        "conversation-working-duration"
    } else {
        match run_outcome(messages) {
            RunOutcome::Complete => "conversation-processed",
            RunOutcome::Failed => "conversation-processed-failed",
            RunOutcome::Stopped => "conversation-processed-stopped",
        }
    }
}
pub(super) fn now_ms() -> i64 {
    (OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}
fn elapsed_ms(
    messages: &[DisplayMessage],
    started_at: Option<i64>,
    active: bool,
    now: i64,
) -> Option<i64> {
    let start = started_at.or_else(|| {
        messages.iter().find(|m| m.role() == "assistant")?.value["timestamp"].as_i64()
    })?;
    let end = if active {
        now
    } else {
        messages
            .iter()
            .rfind(|m| m.role() != "custom")?
            .completed_at?
    };
    end.checked_sub(start).filter(|elapsed| *elapsed >= 0)
}
fn duration_label(ms: i64) -> String {
    let seconds = ms / 1000;
    if seconds < 1 {
        "<1s".into()
    } else if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else {
        format!("{}h {}m", seconds / 3600, seconds % 3600 / 60)
    }
}

pub(super) fn tool_duration_label(ms: u64) -> String {
    if ms < 1_000 {
        return format!("{ms} ms");
    }
    let seconds = if ms < 60_000 {
        let tenths = (ms + 50) / 100;
        if tenths < 600 {
            return format!("{}.{} s", tenths / 10, tenths % 10);
        }
        60
    } else {
        ms / 1_000
    };
    let minutes = seconds / 60 % 60;
    let hours = seconds / 3_600;
    let seconds = seconds % 60;
    if hours == 0 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{hours}h {minutes}m {seconds}s")
    }
}

pub(super) fn timestamp(message: &DisplayMessage) -> Option<String> {
    let millis = if message.role() == "user" {
        message.value["timestamp"].as_i64()
    } else {
        message
            .completed_at
            .or_else(|| message.value["timestamp"].as_i64())
    }?;
    let offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
    let date = OffsetDateTime::from_unix_timestamp_nanos(i128::from(millis) * 1_000_000)
        .ok()?
        .to_offset(offset);
    let now = OffsetDateTime::now_utc().to_offset(offset);
    let clock = format!("{:02}:{:02}", date.hour(), date.minute());
    Some(if date.date() == now.date() {
        clock
    } else {
        format!("{} {clock}", date.date())
    })
}

pub(super) fn response_pair(message: &DisplayMessage) -> Option<(&str, &str)> {
    let value = &message.value;
    let archived = message.entry.is_some() && message.live_revision() == 0;
    if message.role() != "assistant"
        || (!archived && message.completed_at.is_none())
        || value.get("errorMessage").is_some_and(|error| {
            !error.is_null() && error.as_str().is_none_or(|error| !error.trim().is_empty())
        })
        || match value.get("stopReason") {
            None => !archived,
            Some(reason) => !matches!(reason.as_str(), Some("stop" | "length")),
        }
    {
        return None;
    }
    let requested = value["model"].as_str()?.trim();
    let reported = value["responseModel"].as_str()?.trim();
    if requested.is_empty() || reported.is_empty() || reported == requested {
        return None;
    }
    let visible_text = |text: &str| !text.trim().is_empty();
    let has_text = match &value["content"] {
        Value::String(text) => visible_text(text),
        Value::Array(parts) => parts
            .iter()
            .any(|part| part["type"] == "text" && part["text"].as_str().is_some_and(visible_text)),
        _ => false,
    };
    has_text.then_some((requested, reported))
}

pub(super) fn usage_fields(
    message: &DisplayMessage,
    response: Option<(&str, &str)>,
    cx: &App,
) -> Vec<(String, String)> {
    let mut fields = vec![];
    if let Some((requested, reported)) = response {
        fields.push((
            t(cx, "conversation-usage-request-model"),
            requested.to_owned(),
        ));
        fields.push((
            t(cx, "conversation-usage-response-model"),
            reported.to_owned(),
        ));
    } else if let Some(model) = message.value["model"].as_str().filter(|s| !s.is_empty()) {
        fields.push((t(cx, "conversation-usage-model"), model.to_owned()));
    }
    if let Some(provider) = message.value["provider"].as_str().filter(|s| !s.is_empty()) {
        fields.push((t(cx, "conversation-usage-provider"), provider.to_owned()));
    }
    if let Some(usage) = message.value.get("usage").filter(|v| v.is_object()) {
        for (field, label) in [
            ("input", "conversation-usage-input"),
            ("output", "conversation-usage-output"),
            ("cacheRead", "conversation-usage-cache-read"),
            ("cacheWrite", "conversation-usage-cache-write"),
            ("totalTokens", "conversation-usage-total"),
        ] {
            if let Some(value) = usage[field].as_u64() {
                fields.push((t(cx, label), value.to_string()));
            }
        }
        if let Some(cost) = usage["cost"]["total"]
            .as_f64()
            .filter(|cost| cost.is_finite() && *cost >= 0.)
        {
            fields.push((t(cx, "conversation-usage-cost"), format!("${cost:.6}")));
        }
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::duration_label;
    use super::elapsed_ms;
    use super::process_title_key;
    use gupi_conversation::history::DisplayMessage;

    #[test]
    fn tool_times_keep_zero_round_tenths_and_carry_into_minutes() {
        for (ms, label) in [
            (0, "0 ms"),
            (999, "999 ms"),
            (1_000, "1.0 s"),
            (1_350, "1.4 s"),
            (59_949, "59.9 s"),
            (59_950, "1m 0s"),
            (90_000, "1m 30s"),
            (7_384_000, "2h 3m 4s"),
        ] {
            assert_eq!(super::tool_duration_label(ms), label);
        }
    }

    #[test]
    fn only_the_final_successful_snapshot_can_name_a_different_response_model() {
        use gupi_conversation::conversation::Session;
        use serde_json::json;

        let routed = json!({"role":"assistant","timestamp":1,"stopReason":"stop",
            "content":[{"type":"text","text":"Routed answer"}],
            "provider":"openrouter","model":" openrouter/auto ","responseModel":" anthropic/claude-opus-4.8 "});
        let archived = |id, message| {
            serde_json::from_value(json!({
                "type":"message","id":id,"parentId":null,"timestamp":"2026-01-01T00:00:00Z","message":message,
            })).unwrap()
        };
        let mut session =
            Session::from_rpc_messages(&[json!({"type":"message_start","message":routed})]);
        session.replace_entries_for_test(pi_rpc::protocol::Entries {
            entries: vec![archived("routed", &routed)],
            leaf_id: Some("routed".into()),
        });
        let merged = session.messages(None);
        assert!(merged[0].entry.is_some());
        assert_eq!(super::response_pair(&merged[0]), None);

        let mut final_value = routed.clone();
        final_value.as_object_mut().unwrap().remove("responseModel");
        session.receive_message_for_test("message_end", &json!({"message":final_value}));
        assert_eq!(super::response_pair(&session.messages(None)[0]), None);

        let mut retry = routed.clone();
        retry["timestamp"] = json!(2);
        retry["stopReason"] = json!("aborted");
        session.receive_message_for_test("message_start", &json!({"message":retry}));
        session.receive_message_for_test("message_end", &json!({"message":retry}));
        assert_eq!(super::response_pair(&session.messages(None)[1]), None);
        retry["timestamp"] = json!(3);
        retry["stopReason"] = json!("length");
        session.receive_message_for_test("message_start", &json!({"message":retry}));
        session.receive_message_for_test("message_end", &json!({"message":retry}));
        let expected = Some(("openrouter/auto", "anthropic/claude-opus-4.8"));
        assert_eq!(super::response_pair(&session.messages(None)[2]), expected);
        let archived = DisplayMessage::from_entry(&archived("routed", &routed)).unwrap();
        assert_eq!(super::response_pair(&archived), expected);
        for (key, value) in [
            ("responseModel", json!("openrouter/auto")),
            ("responseModel", json!(33)),
            ("model", json!(" ")),
            ("stopReason", json!("toolUse")),
            ("stopReason", json!("deferred")),
            ("errorMessage", json!("Request failed")),
            (
                "content",
                json!([{"type":"thinking","thinking":"no answer"}]),
            ),
        ] {
            let mut invalid = archived.clone();
            invalid.value_mut()[key] = value;
            assert_eq!(super::response_pair(&invalid), None, "{key}");
        }
        let mut old_archive = archived.clone();
        old_archive
            .value_mut()
            .as_object_mut()
            .unwrap()
            .remove("stopReason");
        old_archive.completed_at = None;
        assert_eq!(super::response_pair(&old_archive), expected);
    }
    #[test]
    fn process_title_tracks_the_last_attempt_instead_of_historical_errors() {
        let message = |role, reason| {
            let mut record = DisplayMessage::new(
                "m".into(),
                serde_json::json! ({ "role" : role , "stopReason" : reason }),
            );
            record.entry = None;
            record.final_answer_part = None;
            record.completed_at = None;
            record
        };
        let mut messages = vec![message("assistant", "error")];
        assert_eq!(
            process_title_key(&messages, true),
            "conversation-working-duration"
        );
        assert_eq!(
            process_title_key(&messages, false),
            "conversation-processed-failed"
        );
        messages.push(message("assistant", "pending"));
        assert_eq!(
            process_title_key(&messages, true),
            "conversation-working-duration"
        );
        messages[1] = message("assistant", "toolUse");
        messages.push(message("toolResult", "error"));
        assert_eq!(
            process_title_key(&messages, true),
            "conversation-working-duration"
        );
        messages.push(message("assistant", "stop"));
        messages.push(message("custom", "error"));
        assert_eq!(
            process_title_key(&messages, false),
            "conversation-processed"
        );
        messages[3] = message("assistant", "aborted");
        assert_eq!(
            process_title_key(&messages, false),
            "conversation-processed-stopped"
        );
        messages[3] = message("assistant", "error");
        assert_eq!(
            process_title_key(&messages, false),
            "conversation-processed-failed"
        );
    }
    #[test]
    fn duration_uses_completion_instead_of_last_request_start() {
        let message = |started, completed| {
            let mut record = DisplayMessage::new(
                "m".into(),
                serde_json::json! ({ "role" : "assistant" , "timestamp" : started }),
            );
            record.entry = None;
            record.final_answer_part = None;
            record.completed_at = completed;
            record
        };
        let messages = vec![message(1000, Some(2500)), message(3000, Some(6500))];
        assert_eq!(elapsed_ms(&messages, None, false, 0), Some(5500));
        assert_eq!(elapsed_ms(&[message(3000, None)], None, false, 0), None);
        assert_eq!(
            elapsed_ms(&[message(3000, Some(2000))], None, false, 0),
            None
        );
        // Count from Pi's user timestamp even before an assistant exists.
        assert_eq!(elapsed_ms(&[], Some(500), true, 1000), Some(500));
        // Final answer output keeps counting, and only the end freezes the value.
        assert_eq!(elapsed_ms(&messages, Some(500), true, 5000), Some(4500));
        assert_eq!(elapsed_ms(&messages, Some(500), true, 6000), Some(5500));
        assert_eq!(elapsed_ms(&messages, Some(500), false, 9000), Some(6000));
        let mut with_plugin = messages.clone();
        let mut plugin = message(8000, Some(9000));
        plugin.value_mut()["role"] = serde_json::json!("custom");
        with_plugin.push(plugin);
        assert_eq!(
            elapsed_ms(&with_plugin, Some(500), false, 10000),
            Some(6000)
        );
        assert_eq!(duration_label(62000), "1m 2s");
    }
}
