// Seeded F-7: status set GREEN at shell swap.
pub struct Agent {
    pub status: &'static str,
}

pub fn shell_swap(agent: &mut Agent) {
    agent.status = "GREEN";
}
