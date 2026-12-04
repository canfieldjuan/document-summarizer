use document_summarizer_lib::pipeline::contracts::ModelRuntimeFailure;
use local_connect_model_client::Error;
use serde::Serialize;

/// The tag retains the client variant; delivery certainty exists only on the three
/// variants whose transport supplies it. Never serialize the error message or paths.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type")]
pub enum ClientCause {
    ExchangeCancelled {
        delivery_unknown: bool,
    },
    ExchangeDeadline {
        delivery_unknown: bool,
    },
    ExchangeFailed {
        reason: &'static str,
        delivery_unknown: bool,
    },
    RegistrationCancelled,
    RegistrationDeadline,
    DeadlineOverflow,
    G1Permit {
        reason: &'static str,
    },
    G1Budget,
    G1Step,
    G1Checker,
    SessionSpent,
    G1CompletionForbidden,
    RegistrationInvalid {
        reason: &'static str,
    },
    ProfileMismatch,
    NotReady,
    HostExited,
    HostFailure {
        reason: &'static str,
    },
    PeerChanged,
    Protocol {
        reason: &'static str,
    },
    Limit {
        reason: &'static str,
    },
    Io,
    Primitive,
    UnsupportedPlatform,
    Unavailable,
    CanaryBinding,
    CanaryMismatch,
    CanaryStatus {
        status: u16,
    },
    CanaryLeaderFailed,
    Cancelled,
    Deadline,
    CleanupPending,
}
impl From<Error> for ClientCause {
    fn from(e: Error) -> Self {
        match e {
            Error::ExchangeCancelled { delivery_unknown } => {
                Self::ExchangeCancelled { delivery_unknown }
            }
            Error::ExchangeDeadline { delivery_unknown } => {
                Self::ExchangeDeadline { delivery_unknown }
            }
            Error::ExchangeFailed {
                reason,
                delivery_unknown,
            } => Self::ExchangeFailed {
                reason,
                delivery_unknown,
            },
            Error::G1Permit(reason) => Self::G1Permit { reason },
            Error::G1Budget => Self::G1Budget,
            Error::G1Step => Self::G1Step,
            Error::G1Checker => Self::G1Checker,
            Error::SessionSpent => Self::SessionSpent,
            Error::G1CompletionForbidden => Self::G1CompletionForbidden,
            Error::RegistrationCancelled => Self::RegistrationCancelled,
            Error::RegistrationDeadline => Self::RegistrationDeadline,
            Error::DeadlineOverflow => Self::DeadlineOverflow,
            Error::RegistrationInvalid(reason) => Self::RegistrationInvalid { reason },
            Error::ProfileMismatch => Self::ProfileMismatch,
            Error::NotReady => Self::NotReady,
            Error::HostExited => Self::HostExited,
            Error::HostFailure(reason) => Self::HostFailure { reason },
            Error::PeerChanged => Self::PeerChanged,
            Error::Protocol(reason) => Self::Protocol { reason },
            Error::Limit(reason) => Self::Limit { reason },
            Error::Io(_) => Self::Io,
            Error::Primitive(_) => Self::Primitive,
            Error::UnsupportedPlatform => Self::UnsupportedPlatform,
            Error::Unavailable => Self::Unavailable,
            Error::CanaryBinding => Self::CanaryBinding,
            Error::CanaryMismatch => Self::CanaryMismatch,
            Error::CanaryStatus(status) => Self::CanaryStatus { status },
            Error::CanaryLeaderFailed => Self::CanaryLeaderFailed,
            Error::Cancelled { .. } => Self::Cancelled,
            Error::Deadline { .. } => Self::Deadline,
            Error::CleanupPending { .. } => Self::CleanupPending,
        }
    }
}
impl ClientCause {
    pub fn failure(&self) -> ModelRuntimeFailure {
        let code = match self {
            Self::G1Permit { .. } => "G1_PERMIT_REFUSED",
            Self::G1Budget | Self::Limit { .. } => "G1_BUDGET_REFUSED",
            Self::ExchangeCancelled { .. } | Self::RegistrationCancelled | Self::Cancelled => {
                "G1_CANCELLED"
            }
            Self::ExchangeDeadline { .. }
            | Self::RegistrationDeadline
            | Self::DeadlineOverflow
            | Self::Deadline => "G1_DEADLINE",
            Self::G1Checker => "G1_CHECKER_FAILED",
            Self::G1Step | Self::SessionSpent | Self::G1CompletionForbidden => "G1_PROGRAM_REFUSED",
            Self::CleanupPending => "G1_CLEANUP_UNCONFIRMED",
            _ => "G1_TRANSPORT_FAILED",
        };
        failure(code)
    }
}
pub(super) fn failure(code: &str) -> ModelRuntimeFailure {
    ModelRuntimeFailure {
        code: code.into(),
        message: format!("Offline Doc Sum preflight: {code}"),
        recoverable: false,
        request_attempts: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exchange_certainty_survives_each_typed_failure() {
        for delivered in [false, true] {
            for (err, code) in [
                (
                    Error::ExchangeCancelled {
                        delivery_unknown: delivered,
                    },
                    "G1_CANCELLED",
                ),
                (
                    Error::ExchangeDeadline {
                        delivery_unknown: delivered,
                    },
                    "G1_DEADLINE",
                ),
                (
                    Error::ExchangeFailed {
                        delivery_unknown: delivered,
                        reason: "HTTP response",
                    },
                    "G1_TRANSPORT_FAILED",
                ),
            ] {
                let cause = ClientCause::from(err);
                assert_eq!(cause.failure().code, code);
                assert!(!cause.failure().recoverable);
                assert_eq!(
                    serde_json::to_value(cause).unwrap()["delivery_unknown"],
                    delivered
                );
            }
        }
        for err in [
            Error::G1Permit("claims"),
            Error::G1Budget,
            Error::G1Checker,
            Error::SessionSpent,
        ] {
            assert!(serde_json::to_value(ClientCause::from(err))
                .unwrap()
                .get("delivery_unknown")
                .is_none());
        }
    }
}
