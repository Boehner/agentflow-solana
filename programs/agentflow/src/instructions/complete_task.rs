use anchor_lang::prelude::*;
use crate::state::{AgentTask, TaskStatus};
use crate::errors::AgentError;

#[derive(Accounts)]
pub struct CompleteTask<'info> {
    #[account(
        mut,
        constraint = task.status == TaskStatus::InProgress @ AgentError::InvalidTaskStatus,
        constraint = task.assigned_agent == controller.key() @ AgentError::UnauthorizedAgent,
        constraint = Clock::get().unwrap().unix_timestamp < task.deadline @ AgentError::TaskExpired
    )]
    pub task: Account<'info, AgentTask>,

    pub controller: Signer<'info>,
}

pub fn handler(
    ctx: Context<CompleteTask>,
    output_hash: [u8; 32],
    output_uri: String,
) -> Result<()> {
    require!(!output_uri.is_empty() && output_uri.len() <= 300, AgentError::InvalidOutputUri);

    let now = Clock::get()?.unix_timestamp;
    let task = &mut ctx.accounts.task;

    task.output_hash = output_hash;
    task.output_uri = output_uri;
    task.status = TaskStatus::PendingVerification;
    task.completed_at = Some(now);

    emit!(TaskCompleted {
        task: ctx.accounts.task.key(),
        agent: ctx.accounts.controller.key(),
        output_hash,
        timestamp: now,
    });

    Ok(())
}

#[event]
pub struct TaskCompleted {
    pub task: Pubkey,
    pub agent: Pubkey,
    pub output_hash: [u8; 32],
    pub timestamp: i64,
}
