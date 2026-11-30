/// Converts a protocol-specific lock owner into [`OwnerKey`].
pub trait ToOwnerKey {
    /// Builds an opaque, collision-resistant [`OwnerKey`] for the lock manager.
    fn to_owner_key(&self) -> OwnerKey;
}

/// Identifier of a lock owner within the lock manager.
///
/// Protocol adapters construct an [`OwnerKey`] from protocol-specific owner representations
/// (such as NLM caller/handle/process ID or NFSv4 lock owner)
/// without exposing protocol types to the core lock manager.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OwnerKey(Vec<u8>);

impl OwnerKey {
    /// Creates a new [`OwnerKey`] from raw identifier bytes.
    ///
    /// Returns `None` if `bytes` is empty, since an empty owner key cannot
    /// uniquely identify a lock holder.
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        (!bytes.is_empty()).then_some(Self(bytes))
    }

    /// Returns the underlying owner identifier bytes.
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
