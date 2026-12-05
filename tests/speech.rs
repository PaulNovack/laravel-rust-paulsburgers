use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn speech_endpoints_are_unavailable_when_voice_services_are_disabled(app: Application) -> laravel::Result<()> {
    app.post("/api/transcribe")
        .attach("audio", Attachment::from_data(b"wav".to_vec(), "recording.wav"))
        .await
        .assert_not_found();

    app.post("/api/speak")
        .json(json!({ "text": "Hello." }))
        .await
        .assert_not_found();

    Ok(())
}
