use laravel::config::Section;
use laravel::inertia::{self, Page, props};

use crate::config::services::Speech;
use crate::services::ordering;

pub async fn show(speech: Section<Speech>) -> laravel::Result<Page> {
    if speech.voice_services_enabled
        && (speech.voice_silence_timeout_ms == 0
            || speech.voice_silence_poll_interval_ms == 0
            || speech.voice_max_segment_duration_ms == 0)
    {
        return Err(std::io::Error::other(
            "VOICE_SILENCE_TIMEOUT_MS, VOICE_SILENCE_POLL_INTERVAL_MS, and VOICE_MAX_SEGMENT_DURATION_MS must be greater than zero.",
        )
        .into());
    }

    let restaurants = ordering::restaurant_choices().await?;
    Ok(inertia::render(
        "Restaurants/Index",
        props! {
            restaurants,
            voiceServicesEnabled => speech.voice_services_enabled,
            voiceSilenceTimeoutMs => speech.voice_silence_timeout_ms,
            voiceSilencePollIntervalMs => speech.voice_silence_poll_interval_ms,
            voiceMaxSegmentDurationMs => speech.voice_max_segment_duration_ms,
        },
    ))
}
