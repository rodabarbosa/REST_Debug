//! req-0001 · RF-007 · RN-012 · RN-017 · CA-007 — Activity trail model.
//!
//! The trail records one outgoing entry before the request leaves and one
//! incoming entry after the answer arrives, even when the request fails
//! (RN-017). It lives in memory for the current session and is never
//! persisted.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Marker that replaces a sensitive value inside the activity trail (RN-012).
pub const REDACTED: &str = "***REDACTED***";

/// One entry of the activity trail (RN-017).
///
/// The entry is serialised with a `direction` discriminator, so the interface
/// tells an outgoing entry from an incoming one without parsing the payload
/// (`docs/requirement/api/api-req-0001.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "direction", rename_all = "UPPERCASE")]
pub enum DebugEvent {
    /// The request that left the application; sensitive values are masked.
    Out {
        /// Milliseconds since the Unix epoch.
        timestamp_ms: u64,
        /// HTTP method of the request.
        method: String,
        /// Address the request was sent to.
        url: String,
        /// Headers of the request, with the sensitive values masked.
        headers: BTreeMap<String, String>,
        /// Body of the request, with the sensitive values masked.
        body: String,
    },
    /// The answer that came back, or the failure that replaced it.
    In {
        /// Milliseconds since the Unix epoch.
        timestamp_ms: u64,
        /// Status of the answer; `None` when the request never reached the
        /// server.
        status: Option<u16>,
        /// Headers of the answer.
        headers: BTreeMap<String, String>,
        /// Body of the answer.
        body: String,
        /// Time the request took, in milliseconds.
        elapsed_ms: u64,
        /// Message of the failure; `None` when the answer arrived.
        error: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rn_017_outgoing_entry_is_tagged_out() {
        let event = DebugEvent::Out {
            timestamp_ms: 1_767_260_102_000,
            method: "GET".to_string(),
            url: "http://localhost:8080/users?page=1".to_string(),
            headers: BTreeMap::new(),
            body: String::new(),
        };

        let json = serde_json::to_value(&event).expect("the entry is serialisable");

        assert_eq!(json["direction"], "OUT");
        assert_eq!(json["method"], "GET");
        assert_eq!(json["url"], "http://localhost:8080/users?page=1");
        assert_eq!(json["timestamp_ms"], 1_767_260_102_000_u64);
    }

    #[test]
    fn rn_017_incoming_entry_carries_status_headers_body_and_elapsed() {
        let mut headers = BTreeMap::new();
        headers.insert("content-type".to_string(), "application/json".to_string());

        let event = DebugEvent::In {
            timestamp_ms: 1_767_260_102_148,
            status: Some(200),
            headers,
            body: "{\"items\":[]}".to_string(),
            elapsed_ms: 148,
            error: None,
        };

        let json = serde_json::to_value(&event).expect("the entry is serialisable");

        assert_eq!(json["direction"], "IN");
        assert_eq!(json["status"], 200);
        assert_eq!(json["headers"]["content-type"], "application/json");
        assert_eq!(json["body"], "{\"items\":[]}");
        assert_eq!(json["elapsed_ms"], 148);
        assert!(json["error"].is_null());
    }

    #[test]
    fn rn_017_incoming_failure_entry_has_no_status() {
        let event = DebugEvent::In {
            timestamp_ms: 1_767_260_102_148,
            status: None,
            headers: BTreeMap::new(),
            body: String::new(),
            elapsed_ms: 3,
            error: Some("connection refused".to_string()),
        };

        let json = serde_json::to_value(&event).expect("the entry is serialisable");

        assert_eq!(json["direction"], "IN");
        assert!(json["status"].is_null());
        assert_eq!(json["error"], "connection refused");
        assert_eq!(json["elapsed_ms"], 3);
    }

    #[test]
    fn ca_007_the_redaction_marker_is_the_contracted_text() {
        assert_eq!(REDACTED, "***REDACTED***");
    }
}
