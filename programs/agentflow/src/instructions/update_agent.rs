use anchor_lang::prelude::*;
use crate::state::AgentIdentity;
use crate::errors::AgentError;

#[derive(Accounts)]
pub struct UpdateAgent<'info> {
    #[account(mut, has_one = controller @ AgentError::UnauthorizedAgent)]
    pub agent: Account<'info, AgentIdentity>,
    pub controller: Signer<'info>,
}

pub fn handler(
    ctx: Context<UpdateAgent>,
    description: Option<String>,
    capabilities: Option<Vec<String>>,
    endpoint_uri: Option<String>,
    is_active: Option<bool>,
) -> Result<()> {
    let agent = &mut ctx.accounts.agent;

    if let Some(d) = description {
        require!(!d.is_empty() && d.len() <= 500, AgentError::InvalidDescription);
        agent.description = d;
    }
    if let Some(caps) = capabilities {
        require!(caps.len() <= AgentIdentity::MAX_CAPABILITIES, AgentError::TooManyCapabilities);
        for cap in &caps { require!(!cap.is_empty() && cap.len() <= AgentIdentity::MAX_CAPABILITY_LEN, AgentError::InvalidCapability); }
        agent.capabilities = caps;
    }
    if let Some(uri) = endpoint_uri {
        require!(!uri.is_empty() && uri.len() <= 200, AgentError::InvalidEndpointUri);
        agent.endpoint_uri = uri;
    }
    if let Some(active) = is_active {
        agent.is_active = active;
    }

    agent.last_active_at = Clock::get()?.unix_timestamp;
    Ok(())
}
