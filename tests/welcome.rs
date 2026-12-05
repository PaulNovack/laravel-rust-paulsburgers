use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Restaurants/Index")
        .equals("voiceServicesEnabled", false)
        .equals("voiceSilenceTimeoutMs", 1000)
        .equals("voiceSilencePollIntervalMs", 100)
        .equals("voiceMaxSegmentDurationMs", 30000)
        .has("restaurants");

    Ok(())
}
