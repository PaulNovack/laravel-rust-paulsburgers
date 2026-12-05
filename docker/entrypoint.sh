#!/bin/sh
set -eu

model_dir=storage/app/models

download_verified() {
    destination=$1
    url=$2
    checksum=$3
    checksum_tool=$4

    if [ -f "$destination" ] && printf '%s  %s\n' "$checksum" "$destination" | "$checksum_tool" --check --status -; then
        return
    fi

    temporary="${destination}.download"
    curl --fail --location --retry 5 --retry-all-errors --output "$temporary" "$url"
    printf '%s  %s\n' "$checksum" "$temporary" | "$checksum_tool" --check -
    mv "$temporary" "$destination"
}

download_file() {
    destination=$1
    url=$2

    if [ -s "$destination" ]; then
        return
    fi

    temporary="${destination}.download"
    curl --fail --location --retry 5 --retry-all-errors --output "$temporary" "$url"
    test -s "$temporary"
    mv "$temporary" "$destination"
}

if [ "${VOICE_SERVICES_ENABLED:-false}" = "true" ]; then
    mkdir -p "$model_dir"
    download_verified \
        "$model_dir/ggml-base.en.bin" \
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.en.bin" \
        "137c40403d78fd54d454da0f9bd998f78703390c" \
        sha1sum
    download_verified \
        "$model_dir/en_US-amy-low.onnx" \
        "https://huggingface.co/rhasspy/piper-voices/resolve/9642c3d66c983be64ac78d7c95eaa30aee17f638/en/en_US/amy/low/en_US-amy-low.onnx" \
        "a5a91abb7de0f104358a25aded480ddacf1ff0762886325886ec406a2e86aab3" \
        sha256sum
    download_file \
        "$model_dir/en_US-amy-low.onnx.json" \
        "https://huggingface.co/rhasspy/piper-voices/resolve/9642c3d66c983be64ac78d7c95eaa30aee17f638/en/en_US/amy/low/en_US-amy-low.onnx.json"
fi

app=/app/target/release/burgerjoint
"$app" migrate

if [ ! -f storage/app/.docker-seeded ]; then
    "$app" db:seed
    touch storage/app/.docker-seeded
fi

if [ -n "${ADMIN_EMAIL:-}" ] && [ -n "${ADMIN_PASSWORD:-}" ]; then
    "$app" admin:bootstrap
fi

exec "$@"
