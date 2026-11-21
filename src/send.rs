// AppleScript and result protocol ported from imsg (https://github.com/steipete/imsg),
// Sources/IMsgCore/MessageSender.swift and AppleScriptSendTransport.swift.
// Copyright (c) 2026 Peter Steinberger. MIT License.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const OSASCRIPT: &str = "/usr/bin/osascript";
const SEND_TIMEOUT: Duration = Duration::from_secs(60);
const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(50);
const RESULT_MARKER: &str = "IMSG_RESULT";
const IMESSAGE_SERVICES: [&str; 2] = ["imessage", "imessagelite"];

// The script only ever resolves the iMessage service, so a recipient without iMessage fails instead of going out as SMS.
pub const SEND_SCRIPT: &str = r#"on run argv
    set dispatchPhase to "pre_dispatch"
    try
        set theRecipient to item 1 of argv
        set theMessage to item 2 of argv
        set chatId to item 3 of argv
        set useChat to item 4 of argv

        tell application "Messages"
            if useChat is "1" then
                set targetChat to get chat id chatId
                set dispatchPhase to "dispatch_started"
                send theMessage to targetChat
            else
                set targetService to first service whose service type is iMessage
                set targetBuddy to buddy theRecipient of targetService
                set dispatchPhase to "dispatch_started"
                send theMessage to targetBuddy
            end if
        end tell
        return "IMSG_RESULT" & tab & "ok" & tab & "completed" & tab & "0"
    on error errorMessage number errorNumber
        if dispatchPhase is "pre_dispatch" then
            return "IMSG_RESULT" & tab & "failure" & tab & "not_started" & tab & (my asciiNumber(errorNumber))
        end if
        return "IMSG_RESULT" & tab & "failure" & tab & "may_have_completed" & tab & (my asciiNumber(errorNumber))
    end try
end run

-- Number-to-text coercion follows the user's locale; sv_SE yields U+2212 for the sign.
on asciiNumber(n)
    if n < 0 then return "-" & ((0 - n) as text)
    return n as text
end asciiNumber
"#;

#[derive(Debug, PartialEq)]
pub enum SendTarget {
    Recipient(String),
    Chat { guid: String },
}

#[derive(Debug, PartialEq)]
pub enum SendFailure {
    /// Nothing was handed to Messages; retrying cannot duplicate the message.
    NotStarted(String),
    /// Messages may have sent it; check the conversation before retrying.
    MayHaveCompleted(String),
}

impl SendTarget {
    pub fn recipient(raw: &str) -> Result<Self, String> {
        let recipient = normalize_recipient(raw);
        if recipient.is_empty() {
            return Err("`to` must be a phone number or Apple ID email.".to_string());
        }
        Ok(Self::Recipient(recipient))
    }

    pub fn chat(guid: &str, service: &str) -> Result<Self, String> {
        if !IMESSAGE_SERVICES.contains(&service.to_lowercase().as_str()) {
            return Err(format!("This chat uses {service}, not iMessage; imessage-mcp never sends SMS."));
        }
        Ok(Self::Chat { guid: guid.to_string() })
    }

    pub fn script_arguments(&self, text: &str) -> [String; 4] {
        match self {
            Self::Recipient(recipient) => [recipient.clone(), text.to_string(), String::new(), "0".to_string()],
            Self::Chat { guid } => [String::new(), text.to_string(), guid.clone(), "1".to_string()],
        }
    }
}

/// Strips formatting from phone numbers and adds +1 to bare US numbers. imsg uses PhoneNumberKit here;
/// numbers from other regions must already be in E.164 (+country code).
pub fn normalize_recipient(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains('@') {
        return trimmed.to_string();
    }
    let is_phone_formatting = |character: char| character.is_ascii_digit() || " ()-.+".contains(character);
    if trimmed.is_empty() || !trimmed.chars().all(is_phone_formatting) {
        return trimmed.to_string();
    }
    let digits: String = trimmed.chars().filter(char::is_ascii_digit).collect();
    match (trimmed.starts_with('+'), digits.len()) {
        (true, _) => format!("+{digits}"),
        (false, 10) => format!("+1{digits}"),
        (false, 11) if digits.starts_with('1') => format!("+{digits}"),
        _ => digits,
    }
}

pub fn send(target: &SendTarget, text: &str) -> Result<(), SendFailure> {
    let mut child = Command::new(OSASCRIPT)
        .args(["-l", "AppleScript", "-"])
        .args(target.script_arguments(text))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| SendFailure::NotStarted("osascript could not be launched.".to_string()))?;

    let script_delivered = child.stdin.take().map(|mut stdin| stdin.write_all(SEND_SCRIPT.as_bytes()).is_ok()).unwrap_or(false);
    if !script_delivered {
        let _ = child.kill();
        let _ = child.wait();
        return Err(SendFailure::NotStarted("The osascript input channel failed before the script was read.".to_string()));
    }

    let deadline = Instant::now() + SEND_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(EXIT_POLL_INTERVAL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(SendFailure::MayHaveCompleted(format!("osascript timed out after {} seconds.", SEND_TIMEOUT.as_secs())));
            }
        }
    }
    let output = child.wait_with_output().map_err(|_| SendFailure::MayHaveCompleted("osascript output could not be read.".to_string()))?;
    if !output.status.success() {
        return Err(SendFailure::MayHaveCompleted("osascript exited without an authoritative delivery phase.".to_string()));
    }
    interpret(&String::from_utf8_lossy(&output.stdout))
}

pub fn interpret(output: &str) -> Result<(), SendFailure> {
    let fields: Vec<&str> = output.trim().split('\t').collect();
    let [RESULT_MARKER, status, phase, error_number] = fields[..] else {
        return Err(SendFailure::MayHaveCompleted("osascript exited without the structured delivery result.".to_string()));
    };
    if status == "ok" {
        return Ok(());
    }
    let detail = format!("Messages automation failed with AppleScript error {error_number}.{}", hint_for(error_number));
    match phase {
        "not_started" => Err(SendFailure::NotStarted(detail)),
        _ => Err(SendFailure::MayHaveCompleted(detail)),
    }
}

fn hint_for(error_number: &str) -> &'static str {
    match error_number {
        "-1743" => " macOS has not allowed this app to control Messages: enable it under System Settings > Privacy & Security > Automation.",
        "-1728" => " Messages has no iMessage chat or buddy for that target.",
        "-600" => " Messages is not running.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipient_send_targets_the_imessage_service_only() {
        let target = SendTarget::recipient("(555) 010-0199").unwrap();
        assert_eq!(target.script_arguments("hi"), ["+15550100199", "hi", "", "0"]);
        assert!(SEND_SCRIPT.contains("first service whose service type is iMessage"));
        assert!(!SEND_SCRIPT.contains("SMS"));
    }

    #[test]
    fn chat_send_passes_the_guid() {
        let target = SendTarget::chat("iMessage;+;chat000000000000000001", "iMessage").unwrap();
        assert_eq!(target.script_arguments("hi"), ["", "hi", "iMessage;+;chat000000000000000001", "1"]);
    }

    #[test]
    fn sms_chats_are_refused() {
        assert!(SendTarget::chat("SMS;-;+15550100199", "SMS").unwrap_err().contains("never sends SMS"));
    }

    #[test]
    fn normalizes_recipients() {
        assert_eq!(normalize_recipient("555-010-0199"), "+15550100199");
        assert_eq!(normalize_recipient("1 (555) 010-0199"), "+15550100199");
        assert_eq!(normalize_recipient("+44 20 7946 0000"), "+442079460000");
        assert_eq!(normalize_recipient(" person@example.com "), "person@example.com");
    }

    #[test]
    fn interprets_structured_results() {
        assert_eq!(interpret("IMSG_RESULT\tok\tcompleted\t0\n"), Ok(()));
        assert!(matches!(interpret("IMSG_RESULT\tfailure\tnot_started\t-1728"), Err(SendFailure::NotStarted(_))));
        assert!(matches!(interpret("IMSG_RESULT\tfailure\tmay_have_completed\t-1712"), Err(SendFailure::MayHaveCompleted(_))));
        assert!(matches!(interpret("garbage"), Err(SendFailure::MayHaveCompleted(_))));
    }
}
