//! Prefix-preserving SVG path and numeric-list parsing is shared with waraq-svg.
//! App document budgets and geometry policy remain with the importer.

pub use waraq_svg::prefix_path::{MAX_PATH_ELEMENTS, numbers_bounded, parse_path_data, parse_path_data_bounded};
