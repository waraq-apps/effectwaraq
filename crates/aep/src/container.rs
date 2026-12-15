//! The `.aep` / `.aepx` container and its typed view come from `waraq-aep`; only the tables that map
//! After Effects effects and layer styles onto EffectWaraq's are kept here.

pub mod effect_map;
pub mod style_map;

pub use waraq_aep::*;
