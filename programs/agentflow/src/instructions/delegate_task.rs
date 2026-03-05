use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{AgentTask, TaskStatus};
use crate::errors::AgentError;

#[derive(Accounts)]
#[instruction(task_id: u64)]
pub struct DelegateTask<'info> {
    #[account(
        init,
        payer = delegator,
        space = AgentTask::LEN,
        seeds = [b"task", delegator.key().as_ref(), task_id.to_le_bytes().as_ref()],
        bump
    )]
    pub task: Account<'info, AgentTask>,

    #[account(mut)]
    pub delegator: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<DelegateTask>,
    task_id: u64,
    description: String,
    reward_lamports: u64,
    deadline: i64,
    required_capability: String,
    input_hash: [u8; 32],
) -> Result<()> {
    require!(!description.is_empty() && description.len() <= 500, AgentError::InvalidTaskDescription);
    require!(reward_lamports > 0, AgentError::ZeroReward);

    let now = Clock::get()?.unix_timestamp;
    require!(deadline > now, AgentError::DeadlineInPast);
    require!(!required_capability.is_empty() && required_capability.len() <= 50, AgentError::InvalidCapability);

    // Lock reward SOL in task PDA
    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.delegator.to_account_info(),
                to: ctx.accounts.task.to_account_info(),
            },
        ),
        reward_lamports,
    )?;

    let task = &mut ctx.accounts.task;
    task.delegator = ctx.accounts.delegator.key();
    task.assigned_agent = Pubkey::default();
    task.agent_identity = Pubkey::default();
    task.task_id = task_id;
    task.description = description.clone();
    task.required_capability = required_capability.clone();
    task.input_hash = input_hash;
    task.output_hash = [0u8; 32];
    task.output_uri = String::new();
    task.reward_lamports = reward_lamports;
    task.status = TaskStatus::Open;
    task.deadline = deadline;
    task.created_at = now;
    task.accepted_at = None;
    task.completed_at = None;
    task.bump = ctx.bumps.task;

    emit!(TaskDelegated {
        task: ctx.accounts.task.key(),
        delegator: task.delegator,
        task_id,
        reward_lamports,
        deadline,
        required_capability,
        timestamp: now,
    });

    Ok(())
}

#[event]
pub struct TaskDelegated {
    pub task: Pubkey,
    pub delegator: Pubkey,
    pub task_id: u64,
    pub reward_lamports: u64,
    pub deadline: i64,
    pub required_capability: String,
    pub timestamp: i64,
}
