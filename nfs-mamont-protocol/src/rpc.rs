//! RPC-level wire types used by the protocol data model.

use num_derive::{FromPrimitive, ToPrimitive};

/// Authentication flavors as defined in RFC 5531 section 6.1.
#[repr(u32)]
#[derive(Debug, Clone, PartialEq, ToPrimitive, FromPrimitive)]
pub enum AuthFlavor {
    None = 0,
    Sys = 1,
    Short = 2,
    Dh = 3,
    RpcSecGss = 6,
}
