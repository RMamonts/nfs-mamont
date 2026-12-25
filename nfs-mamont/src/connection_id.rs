use std::net::{IpAddr, SocketAddr};

/// The connection's ID at the server level. Used in mount and nlm.
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct ConnectionId(SocketAddr);

/// Opaque identifier of a client host, stable across TCP reconnects and `nconnect`.
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct ClientId(IpAddr);

impl ConnectionId {
    /// Creates a new connection ID based on the client's IP address and port.
    pub(crate) fn new(addr: SocketAddr) -> Self {
        ConnectionId(addr)
    }

    /// Consumes the wrapper and returns the inner [`SocketAddr`].
    pub fn into_inner(self) -> SocketAddr {
        self.0
    }

    /// Returns the opaque client host identifier associated with this connection.
    pub fn client_id(self) -> ClientId {
        ClientId(self.0.ip())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test(id: u16) -> Self {
        Self(SocketAddr::from(([127, 0, 0, 1], id)))
    }
}

#[cfg(test)]
impl ClientId {
    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test(id: u8) -> Self {
        Self(IpAddr::from([127, 0, 0, id]))
    }
}
