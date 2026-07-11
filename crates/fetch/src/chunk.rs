/// Represents a chunk of data received from an HTTP response
struct Chunk {
    /// The raw chunk data
    data: String,
    /// The size of the chunk in bytes
    size: u32,
    /// The timestamp when the chunk was received
    timestamp: f32,
    /// The sequential index of this chunk in the response
    index: u32,
}

impl Chunk {
    pub fn new(data: String, size: u32, timestamp: f32, index: u32) -> Self {
        Self {
            data,
            size,
            timestamp,
            index,
        }
    }

    /// Get the raw chunk data
    pub fn get_data(&self) -> &str {
        &self.data
    }

    /// Get the size of the chunk in bytes
    pub fn get_size(&self) -> u32 {
        self.size
    }

    /// Get the timestamp when the chunk was received
    pub fn get_timestamp(&self) -> f32 {
        self.timestamp
    }

    /// Get the sequential index of this chunk
    pub fn get_index(&self) -> u32 {
        self.index
    }
}
