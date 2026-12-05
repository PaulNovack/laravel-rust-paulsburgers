use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Speech {
    #[env("VOICE_SERVICES_ENABLED", default = false)]
    pub voice_services_enabled: bool,
    #[env("WHISPER_MODEL_PATH", default = "storage/app/models/ggml-base.en.bin")]
    pub whisper_model_path: String,
    #[env("WHISPER_THREADS", default = 4)]
    pub whisper_threads: i32,
    #[env("PIPER_MODEL_PATH", default = "storage/app/models/en_US-amy-low.onnx")]
    pub piper_model_path: String,
    #[env("PIPER_CONFIG_PATH", default = "storage/app/models/en_US-amy-low.onnx.json")]
    pub piper_config_path: String,
    #[env("VOICE_SILENCE_TIMEOUT_MS", default = 1000)]
    pub voice_silence_timeout_ms: u64,
    #[env("VOICE_SILENCE_POLL_INTERVAL_MS", default = 100)]
    pub voice_silence_poll_interval_ms: u64,
    #[env("VOICE_MAX_SEGMENT_DURATION_MS", default = 30000)]
    pub voice_max_segment_duration_ms: u64,
}
