use core::fmt;
use std::{sync::{PoisonError}};

use thiserror::Error;

use crate::frame::VideoFormat;

#[derive(Debug, Error)]
pub enum BufferError {
    #[error("Buffer is full. Capacity: {capacity}, Current: {current}")]
    BufferFull {
        capacity: usize,
        current: usize,
    },
    #[error("Buffer is empty")]
    BufferEmpty,

    /// 互斥锁中毒错误
    #[error("Mutex poisoned while accessing buffer")]
    MutexPoisoned,

    /// 帧数据无效错误
    #[error("Invalid frame data: {0}")]
    InvalidFrameData(String),

    /// 不支持的媒体格式错误
    #[error("Unsupported media format: {0}")]
    UnsupportedFormat(String),

    #[error("Operation timed out after {duration_ms} ms")]
    Timeout {
        duration_ms: u64,
    },

    #[error("Internal buffer error")]
    Internal(#[from] Box<dyn std::error::Error + Send + Sync>)
}

#[derive(Debug)]
pub struct BufferStateError {
    error: BufferError,
    buffer_size: usize,
    buffer_capacity: usize,
    frame_count: usize,
    last_frame_type: Option<String>,
}

impl fmt::Display for BufferStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (size: {}/{}, frames: {}, last type: {})",
            self.error,
            self.buffer_size,
            self.buffer_capacity,
            self.frame_count,
            self.last_frame_type.as_deref().unwrap_or("none")
        )
    }
}

impl std::error::Error for BufferStateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

// 为互斥锁中毒错误实现From trait
impl<T> From<PoisonError<T>> for BufferError {
    fn from(_: PoisonError<T>) -> Self {
        BufferError::MutexPoisoned
    }
}

// 为帧验证错误实现From trait
impl From<FrameValidationError> for BufferError {
    fn from(err: FrameValidationError) -> Self {
        BufferError::InvalidFrameData(err.to_string())
    }
}

/// 为帧验证错误定义的自定义错误类型
#[derive(Debug, Error)]
pub enum FrameValidationError {
    #[error("Invalid frame size: expected {expected}, got {actual}")]
    InvalidSize{
        expected: usize,
        actual: usize,
    },

    #[error("Invalid audio sample rate: {0}")]
    InvalidSampleRate(u32),

    #[error("Invalid audio channel count: {0}")]
    InvalidChannelCount(u8),

    #[error("Invalid video resolution: {width}x{height}")]
    InvalidResolution {
        width: u32,
        height: u32,
    }
}

/// 为缓冲区操作提供扩展的错误上下文信息
pub trait BufferErrorExt {
    fn with_state(
        self, 
        buffer_size: usize, 
        buffer_capacity: usize, 
        frame_count: usize, 
        last_frame_type: Option<String>) -> BufferStateError;
}

impl BufferErrorExt for BufferError {
    fn with_state(
            self, 
            buffer_size: usize, 
            buffer_capacity: usize, 
            frame_count: usize, 
            last_frame_type: Option<String>) -> BufferStateError {
        BufferStateError {
            error: self,
            buffer_size,
            buffer_capacity,
            frame_count,
            last_frame_type
        }
    }
}

/// 验证音频帧参数的函数
pub fn validate_audio_frame(
    data: &[u8], 
    sample_rate: u32, 
    channels: u8
) -> Result<(), FrameValidationError> {
    if sample_rate == 0 || sample_rate > 384_000 {
        return Err(FrameValidationError::InvalidSampleRate(sample_rate));
    }

    if channels == 0 || channels > 8 {
        return Err(FrameValidationError::InvalidChannelCount(channels));
    }

    // 检查数据大小是否合理（至少包含一个样本）
    let sample_size = channels as usize * 2; // 假设16位PCM
    if data.len() < sample_size {
        return Err(FrameValidationError::InvalidSize { 
            expected: sample_size, 
            actual: data.len() 
        });
    }
    Ok(())
}

/// 验证视频帧参数的函数
pub fn validate_video_frame(
    data: &[u8],
    width: u32,
    height: u32,
    format: VideoFormat,
) -> Result<(), FrameValidationError> { 
    if width == 0 || height == 0 || width > 8192 || height > 4320 {
        return Err(FrameValidationError::InvalidResolution { width, height});
    }

    let expected_size = match format {
        crate::frame::VideoFormat::YUV420P => (width * height * 3 / 2) as usize,
        crate::frame::VideoFormat::RGB24 => (width * height * 3) as usize,
        crate::frame::VideoFormat::RGBA => (width * height * 4) as usize,
    };

    if data.len() != expected_size {
        return Err(FrameValidationError::InvalidSize { 
            expected: expected_size, 
            actual: data.len()
        });
    }
    Ok(())
}

/// 为错误提供额外的诊断信息
pub fn diagnose_error(error: &BufferError) -> String {
    match error {
        BufferError::BufferFull { capacity, current } => {
            format!("Buffer is at {:.1}% capacity. Consider increasing the buffer size or optimization consumer throughput.",
                (*current as f32 / *capacity as f32) * 100.0)
        }
        BufferError::BufferEmpty => {
            "No frames available. Check producer status or increase producer rate.".to_string()
        }
        BufferError::MutexPoisoned => {
            "Critical system error: Mutex poisoned. Application state may be poisoned.".to_string()
        }
        BufferError::InvalidFrameData(reason) => {
            format!("Frame data is validation failed: {}", reason)
        }
        BufferError::UnsupportedFormat(format) => {
            format!("Format '{}' is not supported. Supported formats: YUV42P, RGB24, RGBA.", format)
        }
        BufferError::Timeout { duration_ms } => {
            format!("Operation timed out after {}ms. System may be overloaded.", duration_ms)
        }
        BufferError::Internal(e) => {
            format!("Internal error occurred: {}", e)
        }
    }
}