#[derive(Clone, Debug)]
pub struct SdfBytes {
    bytes: std::sync::Arc<Vec<u8>>,
    start: usize,
    length: usize,
}
impl PartialEq for SdfBytes {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl Eq for SdfBytes {}
impl SdfBytes {
    pub fn from_vec(bytes: Vec<u8>) -> Self {
        Self::new(bytes)
    }
    pub fn new(bytes: Vec<u8>) -> Self {
        let length = bytes.len();
        Self {
            bytes: std::sync::Arc::new(bytes),
            start: 0,
            length,
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.bytes[self.start..self.start + self.length]
    }
    /// Concatenate visible retained ranges into one independent allocation.
    pub fn concat(&self, other: &Self) -> Self {
        let length = self.length.checked_add(other.length).expect("SDF length");
        let mut bytes = Vec::with_capacity(length);
        bytes.extend_from_slice(self.as_slice());
        bytes.extend_from_slice(other.as_slice());
        Self::new(bytes)
    }
    /// Transfer a unique buffer to a native caller. Partial ranges may compact
    /// in place only when capacity exceeds visible length by at most 64 bytes.
    /// Shared or oversized partial buffers copy, preserving retained aliases.
    pub fn into_vec(self) -> Vec<u8> {
        let complete = self.start == 0 && self.length == self.bytes.len();
        if !complete && self.bytes.capacity() - self.length > 64 {
            return self.as_slice().to_vec();
        }
        match std::sync::Arc::try_unwrap(self.bytes) {
            Ok(mut bytes) => {
                if !complete {
                    bytes.copy_within(self.start..self.start + self.length, 0);
                    bytes.truncate(self.length);
                }
                bytes
            }
            Err(bytes) => bytes[self.start..self.start + self.length].to_vec(),
        }
    }
    pub fn len(&self) -> u64 {
        self.length as u64
    }
    pub fn read(&self, i: u64) -> u8 {
        *self
            .as_slice()
            .get(usize::try_from(i).expect("SDF index"))
            .expect("SDF bounds")
    }
    pub fn slice(&self, offset: u64, length: u64) -> Self {
        let (a, n) = sdf_range(offset, length, self.length);
        Self {
            bytes: self.bytes.clone(),
            start: self.start + a,
            length: n,
        }
    }
    pub fn detach(&self) -> Self {
        Self::new(self.as_slice().to_vec())
    }
    pub fn shares_backing(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.bytes, &other.bytes)
    }
}
fn sdf_range(offset: u64, length: u64, total: usize) -> (usize, usize) {
    let a = usize::try_from(offset).expect("SDF offset");
    let n = usize::try_from(length).expect("SDF length");
    assert!(a <= total && n <= total - a, "SDF bounds");
    (a, n)
}

pub use SdfBytes as RetainedBytes;
impl std::ops::Deref for SdfBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}
