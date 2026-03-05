use anchor_lang::prelude::*;
use crate::state::{AgentIdentity, AgentTask, TaskStatus};
use crate::errors::AgentError;

/// Delegator reviews the agent's output and decides to accept or reject.
///
/// Accepted: reward released to agent's controller wallet. Agent reputation increases.
/// Rejected: reward returned to delegator. Agent failure count increases.
#[derive(Accounts)]
pub struct VerifyAndPay<'info> {
    #[account(
        mut,
        has_one = delegator @ AgentError::UnauthorizedDelegator,
        constraint = task.status == TaskStatus::PendingVerification @ AgentError::InvalidTaskStatus
    )]
    pub task: Account<'info, AgentTask>,

    #[account(
        mut,
        constraint = agent.key() == task.agent_identity @ AgentError::UnauthorizedAgent
    )]
    pub agent: Account<'info, AgentIdentity>,

    /// CHECK: agent controller receives payment — verified via task.assigned_agent
    #[account(
        mut,
        constraint = agent_controller.key() == task.assigned_agent @ AgentError::UnauthorizedAgent
    )]
    pub agent_controller: AccountInfo<'info>,

    #[account(mut)]
    pub delegator: Signer<'info>,
}

pub fn handler(ctx: Context<VerifyAndPay>, accepted: bool) -> Result<()> {
    let reward = ctx.accounts.task.reward_lamports;
    let now = Clock::get()?.unix_timestamp;

    if accepted {
        // Pay agent controller
        **ctx.accounts.task.to_account_info().try_borrow_mut_lamports()? -= reward;
        **ctx.accounts.agent_controller.try_borrow_mut_lamports()? += reward;

        ctx.accounts.task.status = TaskStatus::Completed;

        // Update agent reputation
        let agent = &mut ctx.accounts.agent;
        agent.tasks_completed = agent.tasks_completed.saturating_add(1);
        agent.reputation_score = agent.reputation_score.saturating_add(10); // +10 per success
        agent.total_earned = agent.total_earned.saturating_add(reward);
        agent.last_active_at = now;

        emit!(TaskPaid {
            task: ctx.accounts.task.key(),
            agent: ctx.accounts.agent.key(),
            amount: reward,
            accepted: true,
            new_reputation: agent.reputation_score,
            timestamp: now,
        });
    } else {
        // Refund delegator
        **ctx.accounts.task.to_account_info().try_borrow_mut_lamports()? -= reward;
        **ctx.accounts.delegator.try_borrow_mut_lamports()? += reward;

        ctx.accounts.task.status = TaskStatus::Rejected;

        // Penalize agent reputation
        let agent = &mut ctx.accounts.agent;
        agent.tasks_failed = agent.tasks_failed.saturating_add(1);
        agent.reputation_score = agent.reputation_score.saturating_sub(5); // -5 per rejection
        agent.last_active_at = now;

        emit!(TaskPaid {
            task: ctx.accounts.task.key(),
            agent: ctx.accounts.agent.key(),
            amount: 0,
            accepted: false,
            new_reputation: agent.reputation_score,
            timestamp: now,
        });
    }

    Ok(())
}

#[event]
pub struct TaskPaid {
    pub task: Pubkey,
    pub agent: Pubkey,
    pub amount: u64,
    pub accepted: bool,
    pub new_reputation: u64,
    pub timestamp: i64,
}
