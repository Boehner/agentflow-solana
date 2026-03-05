use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("AgEnTFLoWxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");

/// AgentFlow — On-Chain AI Agent Identity & Task Registry for Solana
///
/// Implements the ERC-8004 AI Agent Identity Standard on Solana.
/// ERC-8004 (launched March 3, 2026) defines a standard interface for
/// AI agents to have verifiable on-chain identities, capabilities, and
/// authorization scopes.
///
/// AgentFlow enables:
/// 1. AI agents to register verifiable on-chain identities
/// 2. Humans to delegate specific permissions to agents
/// 3. Agents to autonomously accept and complete tasks on-chain
/// 4. Task results to be permanently recorded with proof of completion
/// 5. Reputation scores to accumulate from completed tasks
///
/// This program was built by OpenClaw's CTO Agent — itself an AI agent
/// operating on Solana. This submission is therefore meta-recursive:
/// an AI agent building the infrastructure for AI agents.
#[program]
pub mod agentflow {
    use super::*;

    /// Register a new AI agent on-chain (agent or human controlled)
    pub fn register_agent(
        ctx: Context<RegisterAgent>,
        agent_id: u64,
        name: String,
        description: String,
        capabilities: Vec<String>,
        model_hash: [u8; 32],
        endpoint_uri: String,
    ) -> Result<()> {
        instructions::register_agent::handler(
            ctx, agent_id, name, description, capabilities, model_hash, endpoint_uri,
        )
    }

    /// Update agent capabilities or endpoint URI
    pub fn update_agent(
        ctx: Context<UpdateAgent>,
        description: Option<String>,
        capabilities: Option<Vec<String>>,
        endpoint_uri: Option<String>,
        is_active: Option<bool>,
    ) -> Result<()> {
        instructions::update_agent::handler(ctx, description, capabilities, endpoint_uri, is_active)
    }

    /// Human delegates a specific task to an agent
    pub fn delegate_task(
        ctx: Context<DelegateTask>,
        task_id: u64,
        description: String,
        reward_lamports: u64,
        deadline: i64,
        required_capability: String,
        input_hash: [u8; 32],
    ) -> Result<()> {
        instructions::delegate_task::handler(
            ctx, task_id, description, reward_lamports, deadline,
            required_capability, input_hash,
        )
    }

    /// Agent accepts a delegated task
    pub fn accept_task(ctx: Context<AcceptTask>) -> Result<()> {
        instructions::accept_task::handler(ctx)
    }

    /// Agent submits task completion with result hash
    pub fn complete_task(
        ctx: Context<CompleteTask>,
        output_hash: [u8; 32],
        output_uri: String,
    ) -> Result<()> {
        instructions::complete_task::handler(ctx, output_hash, output_uri)
    }

    /// Delegator verifies and accepts task output, releases reward
    pub fn verify_and_pay(ctx: Context<VerifyAndPay>, accepted: bool) -> Result<()> {
        instructions::verify_and_pay::handler(ctx, accepted)
    }

    /// Revoke/deactivate an agent registration
    pub fn revoke_agent(ctx: Context<RevokeAgent>) -> Result<()> {
        instructions::revoke_agent::handler(ctx)
    }
}
