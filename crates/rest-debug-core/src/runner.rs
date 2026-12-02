//! req-0001 · RF-006 · RN-014 · RN-015 · RN-017 · CA-006 · CA-012 — Runner controller.
//!
//! The controller starts work on a background task and exposes a non-blocking
//! polling surface to the interface. It never blocks the caller on a channel
//! receive and never shares a mutable queue through `Arc<Mutex<_>>`.
//! The transport is injected so this slice stays pure in wave 1.

use std::future::Future;

use tokio::runtime::Handle;
use tokio::sync::mpsc;

use crate::debug::DebugEvent;
use crate::error::ErrorPayload;
use crate::http::ExecutionResult;

/// req-0001 · RF-006 · RN-014 · CA-006 — Default number of messages the interface queue can hold.
pub const CHANNEL_CAPACITY: usize = 64;

/// req-0001 · RF-006 · RN-017 · CA-006 — One message delivered to the interface thread.
#[derive(Debug)]
pub enum UiRunnerMessage {
    /// A trail entry produced while the request was running (RN-017).
    DebugLog(DebugEvent),
    /// The final outcome of the request.
    Finished(Result<ExecutionResult, ErrorPayload>),
}

/// req-0001 · RF-006 · RN-014 · RN-017 · CA-006 — Starts background work and hands its messages to the interface.
#[derive(Debug)]
pub struct RunnerController {
    tx: mpsc::Sender<UiRunnerMessage>,
    rx: mpsc::Receiver<UiRunnerMessage>,
    handle: Option<Handle>,
}

impl RunnerController {
    /// Creates a controller with the default queue capacity.
    pub fn new() -> Self {
        Self::with_capacity(CHANNEL_CAPACITY)
    }

    /// Creates a controller with an explicit queue capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        let (tx, rx) = mpsc::channel(capacity);
        Self {
            tx,
            rx,
            handle: Handle::try_current().ok(),
        }
    }

    /// Returns the producer endpoint for work started elsewhere.
    pub fn sender(&self) -> mpsc::Sender<UiRunnerMessage> {
        self.tx.clone()
    }

    /// Starts an execution on a background task and returns immediately (RN-014).
    pub fn trigger_request<F, Fut>(&self, execution: F)
    where
        F: FnOnce(mpsc::Sender<UiRunnerMessage>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<ExecutionResult, ErrorPayload>> + Send + 'static,
    {
        let tx = self.tx.clone();
        let task = async move {
            let outcome = execution(tx.clone()).await;
            let _ = tx.send(UiRunnerMessage::Finished(outcome)).await;
        };

        if let Some(handle) = &self.handle {
            std::mem::drop(handle.spawn(task));
        } else {
            std::mem::drop(tokio::spawn(task));
        }
    }

    /// Drains every pending message without waiting (RN-014).
    pub fn poll_ui_messages(&mut self) -> Vec<UiRunnerMessage> {
        let mut messages = Vec::new();
        while let Ok(message) = self.rx.try_recv() {
            messages.push(message);
        }
        messages
    }
}

impl Default for RunnerController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};

    fn sample_result() -> ExecutionResult {
        ExecutionResult {
            request: crate::http::CapturedPayload {
                method: "GET".to_string(),
                url: "http://localhost:8080/users".to_string(),
                headers: BTreeMap::new(),
                body: String::new(),
            },
            response: crate::http::CapturedResponse {
                status: 200,
                headers: BTreeMap::new(),
                body: String::new(),
                display_body: String::new(),
                elapsed_ms: 1,
            },
            debug_events: Vec::new(),
            missing_vars: Vec::new(),
        }
    }

    async fn drain(controller: &mut RunnerController, expected: usize) -> Vec<UiRunnerMessage> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut messages = Vec::new();
        while Instant::now() < deadline {
            messages.extend(controller.poll_ui_messages());
            if messages.len() >= expected {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        messages
    }

    #[tokio::test]
    async fn rn_014_poll_does_not_block_when_no_message_is_pending() {
        let mut controller = RunnerController::new();
        let started = Instant::now();

        let messages = controller.poll_ui_messages();

        assert!(messages.is_empty());
        assert!(started.elapsed() < Duration::from_millis(500));
    }

    #[tokio::test]
    async fn rn_014_messages_reach_the_interface_thread_without_loss() {
        let mut controller = RunnerController::new();
        controller.trigger_request(|tx| async move {
            let _ = tx
                .send(UiRunnerMessage::DebugLog(DebugEvent::Out {
                    timestamp_ms: 1,
                    method: "GET".to_string(),
                    url: "http://localhost:8080/users".to_string(),
                    headers: BTreeMap::new(),
                    body: String::new(),
                }))
                .await;
            Ok(sample_result())
        });

        let messages = drain(&mut controller, 2).await;

        assert_eq!(messages.len(), 2);
        assert!(matches!(messages[0], UiRunnerMessage::DebugLog(_)));
        assert!(matches!(messages[1], UiRunnerMessage::Finished(Ok(_))));
        assert!(controller.poll_ui_messages().is_empty());
    }

    #[tokio::test]
    async fn rn_014_trigger_request_returns_before_the_work_finishes() {
        let mut controller = RunnerController::new();
        let (gate_tx, gate_rx) = tokio::sync::oneshot::channel::<()>();

        let started = Instant::now();
        controller.trigger_request(move |_tx| async move {
            let _ = gate_rx.await;
            Ok(sample_result())
        });
        assert!(started.elapsed() < Duration::from_millis(500));
        assert!(controller.poll_ui_messages().is_empty());

        let _ = gate_tx.send(());
        let messages = drain(&mut controller, 1).await;
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], UiRunnerMessage::Finished(Ok(_))));
    }

    #[tokio::test]
    async fn rn_017_the_real_executor_delivers_out_and_in_messages_to_the_interface() {
        use crate::environment::EnvironmentDoc;
        use crate::http::{execute_request, RequestSpec};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a local port is bound");
        let address = listener.local_addr().expect("the address is known");
        drop(listener);
        let spec = RequestSpec {
            url: format!("http://{address}/users"),
            ..RequestSpec::default()
        };
        let client = reqwest::Client::new();
        let mut controller = RunnerController::new();

        controller.trigger_request(move |tx| {
            let client = client.clone();
            let spec = spec.clone();
            async move { execute_request(&client, &spec, &EnvironmentDoc::default(), 5, &tx).await }
        });

        let messages = drain(&mut controller, 3).await;

        assert_eq!(messages.len(), 3);
        assert!(matches!(
            messages[0],
            UiRunnerMessage::DebugLog(DebugEvent::Out { .. })
        ));
        assert!(matches!(
            messages[1],
            UiRunnerMessage::DebugLog(DebugEvent::In { status: None, .. })
        ));
        assert!(matches!(messages[2], UiRunnerMessage::Finished(Err(_))));
    }
}
