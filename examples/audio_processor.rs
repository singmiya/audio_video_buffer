use std::{time::Duration};
use std::thread;

use audio_video_buffer::AudioVideoBuffer;


fn main() {
    let buffer = AudioVideoBuffer::new(10);
    let producer = thread::spawn({
        let buffer = buffer.clone();
        move || {
            for i in 0..100 {
                let data = vec![0u8; 1920];
                buffer.add_audio_frame(data, 48000, 2).unwrap();
                println!("Produced audio frame {}", i);
                thread::sleep(Duration::from_millis(10));
            }
        }   
    });

    let consumer = thread::spawn({
        let buffer = buffer.clone();
        move || {
            for i in 0..100 {
                let frame = buffer.get_next_frame().unwrap();
                if let audio_video_buffer::frame::MediaFrame::Audio(audio) = frame {
                    println!("Consumed audio frame {}: {} samples", i, audio.data().len())
                }
            }
        }
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}