#!/usr/bin/env bash
# Build libudroid_jni.so untuk semua ABI dan taruh di jniLibs (dipakai Gradle).
# Prasyarat (di PC / GitHub Actions, BUKAN Termux):
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   cargo install cargo-ndk
#   export ANDROID_NDK_HOME=/path/ke/ndk
set -euo pipefail
cd "$(dirname "$0")/.."
cargo ndk \
  -t arm64-v8a -t armeabi-v7a -t x86_64 \
  --platform 26 \
  -o android/app/src/main/jniLibs \
  build --release -p udroid-jni
echo "Selesai: android/app/src/main/jniLibs/<abi>/libudroid_jni.so"
