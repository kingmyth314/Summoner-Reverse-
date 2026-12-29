//! The test of the agent's `summon` command (agent.rs), apart from the game so that it can be tested.

/// `summon` during a cutscene whose script animations lie in the summon pool: creating the creature empties the pool
/// (charinfo_select_mempool) and overwrites them, and the next frame reads a NULL bone_weights. A cast cannot get there,
/// because a cutscene's start resets every caster (src/rust/notes/r21-summon-crash.md, 2026-12-29).
pub fn summon_pool_busy(game_flags: u32, gf_cutscene: u32, pool_offset: u32) -> bool {
    game_flags & gf_cutscene != 0 && pool_offset != 0
}

#[cfg(test)]
mod tests {
    use super::summon_pool_busy;

    #[test]
    fn summon_is_refused_only_while_a_cutscene_uses_the_pool() {
        assert!(summon_pool_busy(0x221, 0x20, 0x1bf0));
        assert!(!summon_pool_busy(0x221, 0x20, 0)); // a cutscene without script animations in the pool
        assert!(!summon_pool_busy(0x201, 0x20, 0x1bf0)); // no cutscene: the pool holds an earlier summon
    }
}
