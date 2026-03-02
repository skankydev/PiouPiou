use crate::playing::background::BackgroundType;
use super::wave::Wave;

pub struct Level {
    pub background_type: BackgroundType,
    pub waves: Vec<Wave>,
    pub level: u8,
    pub music_intro: String,
    pub music_loop: String,
    pub music_intro_duration: f32,
}