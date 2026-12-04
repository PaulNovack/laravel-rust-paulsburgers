use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use piper_rs::Piper;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

static WHISPER: OnceLock<Mutex<Option<Arc<WhisperContext>>>> = OnceLock::new();
static PIPER: OnceLock<Mutex<Option<Piper>>> = OnceLock::new();

pub async fn transcribe(bytes: Vec<u8>, model_path: String, threads: i32) -> Result<String, String> {
    tokio::task::spawn_blocking(move || transcribe_blocking(&bytes, &model_path, threads))
        .await
        .map_err(|error| format!("Speech recognition task failed: {error}"))?
}

pub async fn synthesize(text: String, model_path: String, config_path: String) -> Result<Vec<u8>, String> {
    tokio::task::spawn_blocking(move || synthesize_blocking(&text, &model_path, &config_path))
        .await
        .map_err(|error| format!("Speech synthesis task failed: {error}"))?
}

fn transcribe_blocking(bytes: &[u8], model_path: &str, threads: i32) -> Result<String, String> {
    if threads <= 0 {
        return Err("WHISPER_THREADS must be greater than zero.".to_owned());
    }

    let samples = decode_wav(bytes)?;
    let context = whisper_context(model_path)?;
    let mut state = context
        .create_state()
        .map_err(|error| format!("Could not create Whisper state: {error}"))?;
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some("en"));
    params.set_n_threads(threads);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);

    state
        .full(params, &samples)
        .map_err(|error| format!("Whisper transcription failed: {error}"))?;

    Ok(state
        .as_iter()
        .map(|segment| segment.to_string())
        .collect::<String>()
        .trim()
        .to_owned())
}

fn whisper_context(model_path: &str) -> Result<Arc<WhisperContext>, String> {
    let lock = WHISPER.get_or_init(|| Mutex::new(None));
    let mut context = lock.lock().map_err(|_| "Whisper model lock was poisoned.".to_owned())?;

    if let Some(context) = context.as_ref() {
        return Ok(Arc::clone(context));
    }

    let loaded = WhisperContext::new_with_params(model_path, WhisperContextParameters::default())
        .map_err(|error| format!("Could not load Whisper model at {model_path}: {error}"))?;
    let loaded = Arc::new(loaded);
    *context = Some(Arc::clone(&loaded));
    Ok(loaded)
}

fn synthesize_blocking(text: &str, model_path: &str, config_path: &str) -> Result<Vec<u8>, String> {
    let lock = PIPER.get_or_init(|| Mutex::new(None));
    let mut piper = lock.lock().map_err(|_| "Piper model lock was poisoned.".to_owned())?;

    if piper.is_none() {
        *piper = Some(
            Piper::new(Path::new(model_path), Path::new(config_path))
                .map_err(|error| format!("Could not load Piper model: {error}"))?,
        );
    }

    let (samples, sample_rate) = piper
        .as_mut()
        .expect("Piper is initialized above")
        .create(text, false, None, None, None, None)
        .map_err(|error| format!("Piper speech synthesis failed: {error}"))?;

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).map_err(|error| error.to_string())?;
        for sample in samples {
            let sample = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            writer.write_sample(sample).map_err(|error| error.to_string())?;
        }
        writer.finalize().map_err(|error| error.to_string())?;
    }

    Ok(cursor.into_inner())
}

fn decode_wav(bytes: &[u8]) -> Result<Vec<f32>, String> {
    let reader = hound::WavReader::new(Cursor::new(bytes))
        .map_err(|error| format!("Audio must be a readable PCM WAV file: {error}"))?;
    let spec = reader.spec();
    if spec.sample_format != hound::SampleFormat::Int || spec.bits_per_sample != 16 {
        return Err("Audio must be 16-bit PCM WAV.".to_owned());
    }
    if spec.channels == 0 || spec.sample_rate == 0 {
        return Err("Audio WAV has invalid channel or sample-rate metadata.".to_owned());
    }

    let channels = usize::from(spec.channels);
    let samples = reader
        .into_samples::<i16>()
        .map(|sample| {
            sample
                .map(|value| value as f32 / i16::MAX as f32)
                .map_err(|error| format!("Could not decode audio samples: {error}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mono = samples
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect::<Vec<_>>();

    if spec.sample_rate == 16_000 {
        return Ok(mono);
    }

    let output_len = mono.len() * 16_000 / spec.sample_rate as usize;
    if output_len == 0 {
        return Err("Audio is too short to transcribe.".to_owned());
    }
    let ratio = spec.sample_rate as f64 / 16_000.0;
    Ok((0..output_len)
        .map(|index| {
            let position = index as f64 * ratio;
            let left = position.floor() as usize;
            let right = (left + 1).min(mono.len() - 1);
            let fraction = (position - left as f64) as f32;
            mono[left] * (1.0 - fraction) + mono[right] * fraction
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{decode_wav, transcribe_blocking};
    use std::io::Cursor;

    fn pcm_wav() -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let spec = hound::WavSpec {
                channels: 1,
                sample_rate: 16_000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut writer = hound::WavWriter::new(&mut cursor, spec).unwrap();
            writer.write_sample(0_i16).unwrap();
            writer.finalize().unwrap();
        }
        cursor.into_inner()
    }

    #[test]
    fn rejects_audio_that_is_not_a_wav() {
        let error = decode_wav(b"not audio").unwrap_err();
        assert!(error.contains("readable PCM WAV"));
    }

    #[test]
    fn reports_a_missing_whisper_model() {
        let error = transcribe_blocking(&pcm_wav(), "/missing/whisper-model.bin", 4).unwrap_err();
        assert!(error.contains("Could not load Whisper model at /missing/whisper-model.bin"));
    }
}
