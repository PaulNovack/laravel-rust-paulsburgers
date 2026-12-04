export function isNonSpeechTranscription(text: string): boolean {
    const normalized = text
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, ' ')
        .trim();
    return normalized === 'music' || normalized === 'upbeat music' || normalized === 'blank audio';
}

export function stripTranscriptionArtifacts(text: string): string {
    return text
        .replace(/\[(?:silence|blank[_\s]+audio)\]/gi, ' ')
        .replace(/^\s*(?:silence|pause)\s+/i, ' ')
        .replace(/\s+(?:blank[_\s]+audio)\s*$/i, ' ')
        .replace(/\s+/g, ' ')
        .trim();
}

export function createAudioContextWithoutOutput(): AudioContext {
    const options = { latencyHint: 'interactive' as const, sinkId: { type: 'none' } };
    return new AudioContext(options);
}

export async function transcribeAudio(blob: Blob, fileName: string): Promise<string> {
    const wav = await convertToWav(blob);
    const form = new FormData();
    form.append('audio', wav, fileName.replace(/\.[^.]+$/, '') + '.wav');
    const response = await fetch('/api/transcribe', {
        method: 'POST',
        body: form,
        credentials: 'same-origin',
    });
    const payload = (await response.json()) as { text?: string; error?: string };
    if (!response.ok) {
        throw new Error(payload.error ?? 'Transcription failed.');
    }

    return payload.text?.trim() ?? '';
}

async function convertToWav(blob: Blob): Promise<Blob> {
    const context = new OfflineAudioContext(1, 1, 16_000);
    const decoded = await context.decodeAudioData(await blob.arrayBuffer());
    const source = decoded.getChannelData(0);
    const outputLength = Math.floor((source.length * 16_000) / decoded.sampleRate);
    const samples = new Float32Array(outputLength);
    const ratio = decoded.sampleRate / 16_000;
    for (let index = 0; index < outputLength; index += 1) {
        const position = index * ratio;
        const left = Math.floor(position);
        const right = Math.min(left + 1, source.length - 1);
        const fraction = position - left;
        samples[index] = source[left] * (1 - fraction) + source[right] * fraction;
    }

    const buffer = new ArrayBuffer(44 + samples.length * 2);
    const view = new DataView(buffer);
    writeAscii(view, 0, 'RIFF');
    view.setUint32(4, 36 + samples.length * 2, true);
    writeAscii(view, 8, 'WAVE');
    writeAscii(view, 12, 'fmt ');
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, 16_000, true);
    view.setUint32(28, 32_000, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    writeAscii(view, 36, 'data');
    view.setUint32(40, samples.length * 2, true);
    for (let index = 0; index < samples.length; index += 1) {
        const sample = Math.max(-1, Math.min(1, samples[index]));
        view.setInt16(44 + index * 2, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true);
    }
    return new Blob([buffer], { type: 'audio/wav' });
}

function writeAscii(view: DataView, offset: number, value: string) {
    for (let index = 0; index < value.length; index += 1) {
        view.setUint8(offset + index, value.charCodeAt(index));
    }
}
