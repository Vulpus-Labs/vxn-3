//! Balance's tilt (ADR 0002 §4): a voice whose Character is a Balance
//! is as loud at one end as at the other. Its two layers alone aren't,
//! and by how much depends on the kit, so the tilt is measured, kit by
//! kit, by `tests/balance.rs`, which writes [`TILT_DB`]
//! (`VXN3_BLESS=1 cargo test -p vxn3-engine --test balance`).

use vxn3_params::Voice;

include!("balance_table.rs");

/// Voice `voice`'s tilt at Kit `kit` (a Kit parameter's value), dB:
/// how much louder its second layer alone is than its first.
#[must_use]
pub fn tilt(voice: Voice, kit: f32) -> f32 {
    TILT_DB[voice.position()][crate::kit_position(kit)]
}
