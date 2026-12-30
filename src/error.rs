use std::fmt;

use crate::cli::HookEvent;

const EXIT_FAILURE: u8 = 1;

/// Claude Code blocks a tool call only when its hook exits with 2.
/// Any other failure code lets the call through.
const EXIT_BLOCK_TOOL_CALL: u8 = 2;

#[derive(Debug)]
pub enum Error {
    CommandNotImplemented { command: String },
    HookNotImplemented { event: HookEvent },
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::CommandNotImplemented { .. } => EXIT_FAILURE,
            Error::HookNotImplemented { .. } => EXIT_BLOCK_TOOL_CALL,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::CommandNotImplemented { command } => {
                write!(formatter, "`{command}` is not implemented yet")
            }
            Error::HookNotImplemented { event } => {
                write!(
                    formatter,
                    "blocked: the {event:?} guardrail is not implemented yet"
                )
            }
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unimplemented_hook_blocks_the_tool_call() {
        let error = Error::HookNotImplemented {
            event: HookEvent::PreToolUse,
        };

        assert_eq!(error.exit_code(), EXIT_BLOCK_TOOL_CALL);
    }
}
