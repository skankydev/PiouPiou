use crate::playing::background::BackgroundType;
use super::wave::Wave;

pub struct Level {
    pub background_type: BackgroundType,
    pub waves: Vec<Wave>,
}