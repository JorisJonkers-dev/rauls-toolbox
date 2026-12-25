// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-testkit
//! Synthetic LAND subrecords. The writer moved to `nvdata-land`, with the reader that uses it; it stays reachable
//! here under its old path.

pub use nvdata_land::heights::{SCALE, SIDE, VHGT_LEN};
pub use nvdata_land::write::{
    Heights, encode_atxt, encode_btxt, encode_vclr, encode_vhgt, encode_vnml, encode_vtxt,
};
