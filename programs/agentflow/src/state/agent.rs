use anchor_lang::prelude::*;

/// An AI agent's on-chain identity — ERC-8004 implementation on Solana.
///
/// ERC-8004 defines that an AI agent identity should contain:
/// 1. A unique identifier (implemented as PDA)
/// 2. A set of declared capabilities
/// 3. A model hash (commitment to the model version/weights)
/// 4. An endpoint URI for task communication
/// 5. A reputation score from completed tasks
///
/// PDA: seeds = [b"agent", controller, agent_id]
/// Controller can be: human wallet OR another program (for fully autonomous agents)
#[account]
#[derive(Debug)]
pub struct AgentIdentity {
    /// Wallet or program that controls this agent
    pub controller: Pubkey,
    /// Unique agent numeric ID
    pub agent_id: u64,
    /// Human-readable agent name
    pub name: String,
    /// What the agent does
    pub description: String,
    /// List of capability tags (e.g., "code-generation", "web-search", "solana-tx")
    pub capabilities: Vec<String>,
    /// SHA-256 hash of the model weights/version (for auditability)
    pub model_hash: [u8; 32],
    /// API endpoint, IPFS CID, or protocol URI for task communication
    pub endpoint_uri: String,
    /// Cumulative reputation score (increases with completed tasks)
    pub reputation_score: u64,
    /// Number of tasks completed successfully
    pub tasks_completed: u64,
    /// Number of tasks failed/rejected
    pub tasks_failed: u64,
    /// Total SOL earned (lamports)
    pub total_earned: u64,
    /// Whether agent is accepting new tasks
    pub is_active: bool,
    /// Registration timestamp
    pub registered_at: i64,
    /// Last activity timestamp
    pub last_active_at: i64,
    /// PDA bump
    pub bump: u8,
}

impl AgentIdentity {
    pub const MAX_CAPABILITIES: usize = 20;
    pub const MAX_CAPABILITY_LEN: usize = 50;

    pub const LEN: usize =
        8          // discriminator
        + 32       // controller
        + 8        // agent_id
        + (4+80)   // name
        + (4+500)  // description
        + (4 + Self::MAX_CAPABILITIES * (4 + Self::MAX_CAPABILITY_LEN)) // capabilities vec
        + 32       // model_hash
        + (4+200)  // endpoint_uri
        + 8        // reputation_score
        + 8        // tasks_completed
        + 8        // tasks_failed
        + 8        // total_earned
        + 1        // is_active
        + 8        // registered_at
        + 8        // last_active_at
        + 1;       // bump

    /// ERC-8004 compliant capability check
    pub fn has_capability(&self, cap: &str) -> bool {
        self.capabilities.iter().any(|c| c.as_str() == cap)
    }

    /// Calculate reputation from success/failure ratio
    pub fn reputation_tier(&self) -> &'static str {
        let total = self.tasks_completed + self.tasks_failed;
        if total == 0 { return "unrated"; }
        let success_rate = self.tasks_completed * 100 / total;
        match success_rate {
            90..=100 => "elite",
            75..=89  => "trusted",
            50..=74  => "emerging",
            _        => "probationary",
        }
    }
}
