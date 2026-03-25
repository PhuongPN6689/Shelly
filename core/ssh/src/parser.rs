// Terminal Buffer Parser
// Scans terminal output to detect password prompts and other patterns.
// Used for auto-fill suggestions when a "password:" prompt is detected.

use serde::{Deserialize, Serialize};

/// Types of prompts that can be detected in terminal output
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PromptType {
    Password,
    Passphrase,
    Sudo,
    Confirmation,
    Unknown(String),
}

/// Result of scanning terminal output for prompts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedPrompt {
    pub prompt_type: PromptType,
    pub matched_text: String,
    /// Position in the buffer where the prompt was found
    pub offset: usize,
}

/// Common password/passphrase prompt patterns (case-insensitive matching)
const PASSWORD_PATTERNS: &[&str] = &[
    "password:",
    "password for",
    "password de",
    "'s password:",
    "enter password",
    "contraseña:",
    "mot de passe:",
    "mật khẩu:",
];

const PASSPHRASE_PATTERNS: &[&str] = &[
    "passphrase:",
    "enter passphrase",
    "passphrase for",
];

const SUDO_PATTERNS: &[&str] = &[
    "[sudo] password",
    "sudo password",
    "su password",
];

const CONFIRMATION_PATTERNS: &[&str] = &[
    "are you sure",
    "yes/no",
    "(y/n)",
    "[y/n]",
    "continue connecting",
];

/// Scan a chunk of terminal output for password/auth prompts
pub fn scan_for_prompts(buffer: &[u8]) -> Vec<DetectedPrompt> {
    let text = String::from_utf8_lossy(buffer);
    let lower = text.to_lowercase();
    let mut prompts = Vec::new();

    // Check sudo patterns first (more specific)
    for pattern in SUDO_PATTERNS {
        if let Some(offset) = lower.find(pattern) {
            prompts.push(DetectedPrompt {
                prompt_type: PromptType::Sudo,
                matched_text: text[offset..].trim().to_string(),
                offset,
            });
            return prompts; // Return early, sudo is most specific
        }
    }

    // Check passphrase patterns
    for pattern in PASSPHRASE_PATTERNS {
        if let Some(offset) = lower.find(pattern) {
            prompts.push(DetectedPrompt {
                prompt_type: PromptType::Passphrase,
                matched_text: text[offset..].trim().to_string(),
                offset,
            });
            return prompts;
        }
    }

    // Check password patterns
    for pattern in PASSWORD_PATTERNS {
        if let Some(offset) = lower.find(pattern) {
            prompts.push(DetectedPrompt {
                prompt_type: PromptType::Password,
                matched_text: text[offset..].trim().to_string(),
                offset,
            });
            return prompts;
        }
    }

    // Check confirmation patterns
    for pattern in CONFIRMATION_PATTERNS {
        if let Some(offset) = lower.find(pattern) {
            prompts.push(DetectedPrompt {
                prompt_type: PromptType::Confirmation,
                matched_text: text[offset..].trim().to_string(),
                offset,
            });
        }
    }

    prompts
}

/// Check if the latest terminal output line looks like an interactive prompt
/// (line ends without newline and matches a known pattern)
pub fn is_password_prompt(recent_output: &[u8]) -> bool {
    let text = String::from_utf8_lossy(recent_output);
    let lower = text.to_lowercase();

    // Password prompts typically don't end with a newline
    // and contain a colon at the end
    if text.ends_with('\n') || text.ends_with('\r') {
        return false;
    }

    PASSWORD_PATTERNS.iter().any(|p| lower.contains(p))
        || SUDO_PATTERNS.iter().any(|p| lower.contains(p))
        || PASSPHRASE_PATTERNS.iter().any(|p| lower.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_password_prompt() {
        let buffer = b"user@server's password: ";
        let prompts = scan_for_prompts(buffer);
        assert_eq!(prompts.len(), 1);
        assert_eq!(prompts[0].prompt_type, PromptType::Password);
    }

    #[test]
    fn test_detect_sudo_prompt() {
        let buffer = b"[sudo] password for user: ";
        let prompts = scan_for_prompts(buffer);
        assert_eq!(prompts.len(), 1);
        assert_eq!(prompts[0].prompt_type, PromptType::Sudo);
    }

    #[test]
    fn test_detect_ssh_key_confirm() {
        let buffer = b"Are you sure you want to continue connecting (yes/no)? ";
        let prompts = scan_for_prompts(buffer);
        assert!(!prompts.is_empty());
        assert_eq!(prompts[0].prompt_type, PromptType::Confirmation);
    }

    #[test]
    fn test_no_prompt_in_normal_output() {
        let buffer = b"total 8\ndrwxr-xr-x 2 user user 4096 Mar 24 12:00 .\n";
        let prompts = scan_for_prompts(buffer);
        assert!(prompts.is_empty());
    }

    #[test]
    fn test_is_password_prompt_true() {
        assert!(is_password_prompt(b"Password: "));
        assert!(is_password_prompt(b"[sudo] password for root: "));
    }

    #[test]
    fn test_is_password_prompt_false_with_newline() {
        assert!(!is_password_prompt(b"Password: \n"));
    }

    #[test]
    fn test_vietnamese_password_prompt() {
        let buffer = "Mật khẩu: ".as_bytes();
        let prompts = scan_for_prompts(buffer);
        assert_eq!(prompts.len(), 1);
        assert_eq!(prompts[0].prompt_type, PromptType::Password);
    }
}
