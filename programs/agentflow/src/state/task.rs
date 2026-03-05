use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug)]
pub enum TaskStatus {
    /// Posted, waiting for an agent to accept
    Open,
    /// Agent has accepted and is working
    InProgress,
    /// Agent submitted output, awaiting delegator verification
    PendingVerification,
    /// Delegator accepted output — payment released to agent
    Completed,
    /// Delegator rejected output — payment returned to delegator
    Rejected,
    /// Deadline passed without completion — payment returned
    Expired,
}

/// An on-chain task — the unit of work delegated to an AI agent.
///
/// PDA: seeds = [b"task", delegator, task_id]
///
/// The task PDA holds the reward SOL in escrow.
/// Payment is released only when delegator calls verify_and_pay(accepted=true).
/// All inputs and outputs are stored as content-addressed hashes (IPFS/Arweave).
#[account]
#[derive(Debug)]
pub struct AgentTask {
    /// Human who created and funded this task
    pub delegator: Pubkey,
    /// Agent assigned to this task (set on accept)
    pub assigned_agent: Pubkey,
    /// Agent's identity PDA
    pub agent_identity: Pubkey,
    /// Unique task ID
    pub task_id: u64,
    /// Human-readable task description
    pub description: String,
    /// Required capability tag (agent must declare this capability)
    pub required_capability: String,
    /// SHA-256 hash of task input data (stored off-chain at IPFS/Arweave)
    pub input_hash: [u8; 32],
    /// SHA-256 hash of agent's output (set on complete)
    pub output_hash: [u8; 32],
    /// URI where output can be retrieved
    pub output_uri: String,
    /// SOL reward locked in escrow (lamports)
    pub reward_lamports: u64,
    /// Task status
    pub status: TaskStatus,
    /// Deadline (UNIX timestamp)
    pub deadline: i64,
    /// Task creation timestamp
    pub created_at: i64,
    /// Accepted timestamp
    pub accepted_at: Option<i64>,
    /// Completion timestamp
    pub completed_at: Option<i64>,
    /// PDA bump
    pub bump: u8,
}

impl AgentTask {
    pub const LEN: usize =
        8          // discriminator
        + 32       // delegator
        + 32       // assigned_agent
        + 32       // agent_identity
        + 8        // task_id
        + (4+500)  // description
        + (4+50)   // required_capability
        + 32       // input_hash
        + 32       // output_hash
        + (4+300)  // output_uri
        + 8        // reward_lamports
        + 1        // status (enum)
        + 8        // deadline
        + 8        // created_at
        + (1+8)    // accepted_at (Option<i64>)
        + (1+8)    // completed_at (Option<i64>)
        + 1;       // bump
}
