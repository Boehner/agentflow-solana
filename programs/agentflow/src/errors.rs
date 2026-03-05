use anchor_lang::prelude::*;

#[error_code]
pub enum AgentError {
    #[msg("Agent name must be 1–80 characters")]
    InvalidName,
    #[msg("Agent description must be 1–500 characters")]
    InvalidDescription,
    #[msg("Endpoint URI must be 1–200 characters")]
    InvalidEndpointUri,
    #[msg("Maximum 20 capability strings allowed")]
    TooManyCapabilities,
    #[msg("Each capability must be 1–50 characters")]
    InvalidCapability,
    #[msg("Task description must be 1–500 characters")]
    InvalidTaskDescription,
    #[msg("Task reward must be greater than 0")]
    ZeroReward,
    #[msg("Task deadline must be in the future")]
    DeadlineInPast,
    #[msg("Task has already been accepted")]
    TaskAlreadyAccepted,
    #[msg("Task is not in the expected status for this operation")]
    InvalidTaskStatus,
    #[msg("Task deadline has passed")]
    TaskExpired,
    #[msg("Agent is not currently active")]
    AgentInactive,
    #[msg("Only the agent controller can perform this action")]
    UnauthorizedAgent,
    #[msg("Only the task delegator can perform this action")]
    UnauthorizedDelegator,
    #[msg("Output URI must be 1–300 characters")]
    InvalidOutputUri,
    #[msg("Arithmetic overflow")]
    Overflow,
}
