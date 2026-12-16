#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

mod shipyard;
mod whisper_atoll;

pub use shipyard::ShipyardIsland;
pub use whisper_atoll::WhisperAtoll;
