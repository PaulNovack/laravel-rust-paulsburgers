use laravel::config::Section;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::Speech;
use crate::services::speech as speech_service;

#[laravel::input]
#[validate(anyone)]
pub struct TranscribeAudio {
    #[validate(required, extensions("wav"), max_kilobytes(16000))]
    audio: UploadedFile,
}

#[laravel::input]
#[validate(anyone)]
pub struct SpeakText {
    #[validate(required, max_length(2000))]
    text: String,
}

pub async fn transcribe(
    speech: Section<Speech>,
    Valid(input): Valid<TranscribeAudio>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    if !speech.voice_services_enabled {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "Voice services are disabled." })),
        ));
    }

    let bytes = input.audio.bytes().await?;
    match speech_service::transcribe(bytes, speech.whisper_model_path.clone(), speech.whisper_threads).await {
        Ok(text) => Ok((StatusCode::OK, Json(json!({ "text": text })))),
        Err(error) => Ok((StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "error": error })))),
    }
}

pub async fn speak(
    speech: Section<Speech>,
    Valid(input): Valid<SpeakText>,
) -> (StatusCode, [(&'static str, &'static str); 1], Vec<u8>) {
    if !speech.voice_services_enabled {
        return (
            StatusCode::NOT_FOUND,
            [("content-type", "application/json")],
            json!({ "error": "Voice services are disabled." })
                .to_string()
                .into_bytes(),
        );
    }

    match speech_service::synthesize(
        input.text,
        speech.piper_model_path.clone(),
        speech.piper_config_path.clone(),
    )
    .await
    {
        Ok(audio) => (StatusCode::OK, [("content-type", "audio/wav")], audio),
        Err(error) => {
            tracing::error!(%error, "Piper synthesis failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                [("content-type", "application/json")],
                json!({ "error": error }).to_string().into_bytes(),
            )
        }
    }
}
