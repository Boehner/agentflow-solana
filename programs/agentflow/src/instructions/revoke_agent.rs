use anchor_lang::prelude::*;
use crate::state::AgentIdentity;
use crate::errors::AgentError;

#[derive(Accounts)]
pub struct RevokeAgent<'info> {
    #[account(mut, has_one = controller @ AgentError::UnauthorizedAgent)]
    pub agent: Account<'info, AgentIdentity>,
    pub controller: Signer<'info>,
}

pub fn handler(ctx: Context<RevokeAgent>) -> Result<()> {
    ctx.accounts.agent.is_active = false;
    ctx.accounts.agent.last_active_at = Clock::get()?.unix_timestamp;
    msg!("Agent {} revoked by controller", ctx.accounts.agent.key());
    Ok(())
}
