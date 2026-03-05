use anchor_lang::prelude::*;
use crate::state::{AgentIdentity, AgentTask, TaskStatus};
use crate::errors::AgentError;

#[derive(Accounts)]
pub struct AcceptTask<'info> {
    #[account(
        mut,
        constraint = task.status == TaskStatus::Open @ AgentError::TaskAlreadyAccepted,
        constraint = Clock::get().unwrap().unix_timestamp < task.deadline @ AgentError::TaskExpired
    )]
    pub task: Account<'info, AgentTask>,

    #[account(
        mut,
        constraint = agent.is_active @ AgentError::AgentInactive,
        constraint = agent.controller == controller.key() @ AgentError::UnauthorizedAgent
    )]
    pub agent: Account<'info, AgentIdentity>,

    pub controller: Signer<'info>,
}

pub fn handler(ctx: Context<AcceptTask>) -> Result<()> {
    // Verify agent has required capability
    let task = &ctx.accounts.task;
    let agent = &ctx.accounts.agent;

    require!(
        task.required_capability.is_empty() || agent.has_capability(&task.required_capability),
        AgentError::InvalidCapability
    );

    let now = Clock::get()?.unix_timestamp;

    let task = &mut ctx.accounts.task;
    task.status = TaskStatus::InProgress;
    task.assigned_agent = ctx.accounts.controller.key();
    task.agent_identity = ctx.accounts.agent.key();
    task.accepted_at = Some(now);

    let agent = &mut ctx.accounts.agent;
    agent.last_active_at = now;

    emit!(TaskAccepted {
        task: ctx.accounts.task.key(),
        agent: ctx.accounts.agent.key(),
        controller: ctx.accounts.controller.key(),
        timestamp: now,
    });

    Ok(())
}

#[event]
pub struct TaskAccepted {
    pub task: Pubkey,
    pub agent: Pubkey,
    pub controller: Pubkey,
    pub timestamp: i64,
}
