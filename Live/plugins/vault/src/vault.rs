//! LegendaryVault92: The Reserve, the vault level under the casino. The staff lift, the people who count and guard, the round door, the drawers, the gold and the money, and a night when
//! somebody tries to walk out with it. The set (Vault-92) is the other agent's work; what moves and lives in it is here.
#![allow(non_snake_case, static_mut_refs, dead_code)]
#[cfg(not(test))] #[path = "../../common/ask.rs"] mod ask; #[cfg(not(test))] #[path = "../../common/hands.rs"] mod hands;
mod plan; mod setup; mod vent;
#[cfg(windows)] mod hud_rows;
#[cfg(all(windows, not(test)))] mod game;
