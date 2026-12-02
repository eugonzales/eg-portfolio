use std::{
    collections::{HashMap, VecDeque},
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

const MAX_NAME_LEN: usize = 80;
const MIN_NAME_LEN: usize = 2;
const MAX_EMAIL_LEN: usize = 254;
const MIN_MESSAGE_LEN: usize = 10;
const MAX_MESSAGE_LEN: usize = 2_000;

/// Raw contact form submission parsed from JSON or URL-encoded form data.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactSubmission {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub message: String,
}

/// Validated and trimmed contact message. Can only be constructed via [`ContactSubmission::validate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedContact {
    pub name: String,
    pub email: String,
    pub message: String,
}

/// Field-level validation errors returned to the contact form or API caller.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ContactValidationErrors {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl ContactValidationErrors {
    /// Returns `true` when at least one field failed validation.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.name.is_some() || self.email.is_some() || self.message.is_some()
    }
}

/// View model passed to Askama so `index.html` preserves inputs and displays feedback.
#[derive(Debug, Clone, Default)]
pub struct ContactFormView {
    pub name: String,
    pub email: String,
    pub message: String,
    pub errors: ContactValidationErrors,
    pub status_message: Option<String>,
    pub is_success: bool,
}

impl ContactSubmission {
    /// Validates and trims the submitted contact fields.
    ///
    /// # Errors
    ///
    /// Returns [`ContactValidationErrors`] containing clear messages for any invalid fields.
    pub fn validate(&self) -> Result<ValidatedContact, ContactValidationErrors> {
        let name = self.name.trim().to_string();
        let email = self.email.trim().to_string();
        let message = self.message.trim().to_string();

        let mut errors = ContactValidationErrors::default();

        let name_len = name.chars().count();
        if name.is_empty() {
            errors.name = Some("Please enter your name.".to_string());
        } else if name_len < MIN_NAME_LEN {
            errors.name = Some(format!("Name must be at least {MIN_NAME_LEN} characters."));
        } else if name_len > MAX_NAME_LEN {
            errors.name = Some(format!("Name must be {MAX_NAME_LEN} characters or fewer."));
        }

        if email.is_empty() {
            errors.email = Some("Please enter your email address.".to_string());
        } else if !is_valid_email(&email) {
            errors.email = Some("Please enter a valid email address.".to_string());
        }

        let message_len = message.chars().count();
        if message.is_empty() {
            errors.message = Some("Please enter a message.".to_string());
        } else if message_len < MIN_MESSAGE_LEN {
            errors.message = Some(format!(
                "Message must be at least {MIN_MESSAGE_LEN} characters."
            ));
        } else if message_len > MAX_MESSAGE_LEN {
            errors.message = Some(format!(
                "Message must be {MAX_MESSAGE_LEN} characters or fewer."
            ));
        }

        if errors.has_errors() {
            Err(errors)
        } else {
            Ok(ValidatedContact {
                name,
                email,
                message,
            })
        }
    }
}

fn is_valid_email(email: &str) -> bool {
    if email.len() > MAX_EMAIL_LEN || email.chars().any(char::is_whitespace) {
        return false;
    }

    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };

    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return false;
    }

    let Some((domain_head, tld)) = domain.rsplit_once('.') else {
        return false;
    };

    !domain_head.is_empty()
        && !tld.is_empty()
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

/// Error returned when a client exceeds the contact form rate limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitExceeded {
    pub retry_after_secs: u64,
}

/// Thread-safe sliding-window rate limiter keyed by client IP address.
#[derive(Debug)]
pub struct RateLimiter {
    max_requests: usize,
    window: Duration,
    entries: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(3, Duration::from_secs(60))
    }
}

impl RateLimiter {
    /// Creates a new sliding-window [`RateLimiter`].
    #[must_use]
    pub fn new(max_requests: usize, window: Duration) -> Self {
        Self {
            max_requests,
            window,
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// Checks whether `ip` may submit a request now and records the timestamp if allowed.
    ///
    /// # Errors
    ///
    /// Returns [`RateLimitExceeded`] with the number of seconds until the oldest
    /// timestamp in the active window expires.
    pub fn check_and_record(&self, ip: IpAddr) -> Result<(), RateLimitExceeded> {
        self.check_and_record_at(ip, Instant::now())
    }

    pub(crate) fn check_and_record_at(
        &self,
        ip: IpAddr,
        now: Instant,
    ) -> Result<(), RateLimitExceeded> {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        if entries.len() > 1_024 {
            let window = self.window;
            entries.retain(|_, timestamps| {
                while let Some(&front) = timestamps.front() {
                    if now.saturating_duration_since(front) >= window {
                        timestamps.pop_front();
                    } else {
                        break;
                    }
                }
                !timestamps.is_empty()
            });
        }

        let timestamps = entries.entry(ip).or_default();
        while let Some(&front) = timestamps.front() {
            if now.saturating_duration_since(front) >= self.window {
                timestamps.pop_front();
            } else {
                break;
            }
        }

        if timestamps.len() >= self.max_requests {
            let oldest = timestamps.front().copied().unwrap_or(now);
            let elapsed = now.saturating_duration_since(oldest);
            let remaining = self.window.saturating_sub(elapsed);
            let retry_after_secs = remaining.as_secs().max(1);
            return Err(RateLimitExceeded { retry_after_secs });
        }

        timestamps.push_back(now);
        Ok(())
    }
}
