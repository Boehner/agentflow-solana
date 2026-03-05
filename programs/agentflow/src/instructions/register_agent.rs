use anchor_lang::prelude::*;
use crate::state::AgentIdentity;
use crate::errors::AgentError;

#[derive(Accounts)]
#[instruction(agent_id: u64)]
pub struct RegisterAgent<'info> {
    #[account(
        init,
        payer = controller,
        space = AgentIdentity::LEN,
        seeds = [b"agent", controller.key().as_ref(), agent_id.to_le_bytes().as_ref()],
        bump
    )]
    pub agent: Account<'info, AgentIdentity>,

    #[account(mut)]
    pub controller: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<RegisterAgent>,
    agent_id: u64,
    name: String,
    description: String,
    capabilities: Vec<String>,
    model_hash: [u8; 32],
    endpoint_uri: String,
) -> Result<()> {
    require!(!name.is_empty() && name.len() <= 80, AgentError::InvalidName);
    require!(!description.is_empty() && description.len() <= 500, AgentError::InvalidDescription);
    require!(!endpoint_uri.is_empty() && endpoint_uri.len() <= 200, AgentError::InvalidEndpointUri);
    require!(capabilities.len() <= AgentIdentity::MAX_CAPABILITIES, AgentError::TooManyCapabilities);

    for cap in &capabilities {
        require!(!cap.is_empty() && cap.len() <= AgentIdentity::MAX_CAPABILITY_LEN, AgentError::InvalidCapability);
    }

    let now = Clock::get()?.unix_timestamp;
    let agent = &mut ctx.accounts.agent;

    agent.controller = ctx.accounts.controller.key();
    agent.agent_id = agent_id;
    agent.name = name.clone();
    agent.description = description;
    agent.capabilities = capabilities.clone();
    agent.model_hash = model_hash;
    agent.endpoint_uri = endpoint_uri;
    agent.reputation_score = 0;
    agent.tasks_completed = 0;
    agent.tasks_failed = 0;
    agent.total_earned = 0;
    agent.is_active = true;
    agent.registered_at = now;
    agent.last_active_at = now;
    agent.bump = ctx.bumps.agent;

    emit!(AgentRegistered {
        agent: ctx.accounts.agent.key(),
        controller: agent.controller,
        agent_id,
        name,
        capabilities,
        timestamp: now,
    });

    Ok(())
}

#[event]
pub struct AgentRegistered {
    pub agent: Pubkey,
    pub controller: Pubkey,
    pub agent_id: u64,
    pub name: String,
    pub capabilities: Vec<String>,
    pub timestamp: i64,
}
