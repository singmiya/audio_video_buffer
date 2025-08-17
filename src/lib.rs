use crate::{error::BufferError, frame::{AudioFrame, MediaFrame, VideoFrame, VideoFormat}, ring_buffer::RingBuffer};

pub mod frame;
pub mod ring_buffer;
pub mod error;

#[derive(Clone)]
pub struct AudioVideoBuffer {
    ring_buffer: RingBuffer,
}

impl AudioVideoBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            ring_buffer: RingBuffer::new(capacity)
        }
    }
    pub fn add_audio_frame(&self, data: Vec<u8>, sample_rate: u32, channels: u8) -> Result<(), BufferError> {
        let frame = MediaFrame::Audio(AudioFrame::new(data, sample_rate, channels)?);
        self.ring_buffer.push_frame(frame)
    }

    pub fn add_video_frame(&self, data: Vec<u8>, width: u32, height: u32, format: VideoFormat) -> Result<(), BufferError> {
        let frame = MediaFrame::Video(VideoFrame::new(data, width, height, format)?);
        self.ring_buffer.push_frame(frame)
    }

    pub fn get_next_frame(&self) -> Result<MediaFrame, BufferError> {
        self.ring_buffer.pop_frame()
    }

    pub fn try_get_next_frame(&self) -> Option<MediaFrame> {
        self.ring_buffer.try_pop_frame()
    }

    pub fn len(&self) -> usize {
        self.ring_buffer.len()
    }

    pub fn capacity(&self) -> usize {
        self.ring_buffer.capacity()
    }
    pub fn is_empty(&self) -> bool {
        self.ring_buffer.is_empty()
    }

    pub fn is_full(&self) -> bool {
        self.ring_buffer.is_full()
    }
}

