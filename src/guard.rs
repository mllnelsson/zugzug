use crate::cli::HookEvent;
use crate::error::Error;

/// Checks a harness event against the rules in `guardrails/`.
pub fn check_event(event: HookEvent) -> Result<(), Error> {
    Err(Error::HookNotImplemented { event })
}
