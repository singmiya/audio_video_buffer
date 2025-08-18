use std::{collections::VecDeque, sync::{Arc, Condvar, Mutex}};

use crate::frame::{MediaFrame};
use crate::error::BufferError;

// 条件变量作为RingBuffer的字段
#[derive(Clone)]
pub struct RingBuffer {
    buffer: Arc<Mutex<VecDeque<MediaFrame>>>,
    capacity: usize,
    not_empty: Arc<Condvar>,
    not_full: Arc<Condvar>,
}

impl RingBuffer {
    /// 创建新缓冲区
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: Arc::new(Mutex::new(VecDeque::with_capacity(capacity))),
            capacity,
            not_empty: Arc::new(Condvar::new()),
            not_full: Arc::new(Condvar::new()),
        }
    }

    /// 推送帧到缓冲区（零拷贝）
    pub fn push_frame(&self, frame: MediaFrame) -> Result<(), BufferError> {
        // 获取互斥锁
        let mut buffer = self.buffer.lock()?;
        // 等待缓冲区有空间
        while buffer.len() >= self.capacity {
            // 使用条件变量等待，条件变量现在是RingBuffer的字段
            buffer = self.not_full.wait(buffer)?;
        }
        // 添加帧到缓冲区
        buffer.push_back(frame);
        // 通知等待数据的线程
        self.not_empty.notify_one();
        Ok(())
    }
    
    /// 从缓冲区取出帧（零拷贝）
    pub fn pop_frame(&self) -> Result<MediaFrame, BufferError> {
        // 获取互斥锁
        let mut buffer = self.buffer.lock()?;
        // 等待缓冲区有数据
        while buffer.is_empty() {
            // 使用条件变量等待，条件变量现在是RingBuffer的字段
            buffer = self.not_empty.wait(buffer)?;
        }

        // 从缓冲区取出帧
        let frame = buffer.pop_front().ok_or(BufferError::BufferEmpty)?;
        // 通知等待空间的线程
        self.not_full.notify_one();
        Ok(frame)
    }

    /// 尝试无阻塞地获取帧
    pub fn try_pop_frame(&self) -> Option<MediaFrame> {
        let mut buffer = self.buffer.lock().ok()?;
        buffer.pop_front()
    }

    /// 获取当前缓冲区中的帧数量
    pub fn len(&self) -> usize {
        self.buffer.lock().map_or(0, |buffer| buffer.len())
    }

    /// 获取缓冲区容量
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 检查缓冲区是否已满
    pub fn is_full(&self) -> bool {
        self.buffer.lock().map_or(false, |buffer| buffer.len() >= self.capacity)
    }
}