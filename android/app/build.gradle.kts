plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "dev.udroid.app"
    compileSdk = 34

    defaultConfig {
        applicationId = "dev.udroid.app"
        minSdk = 26
        // 28: Android 10+ memblokir exec dari data app untuk targetSdk >= 29 (lihat HANDOFF).
        targetSdk = 28
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }

    packaging {
        // Wajib: .so (libproot.so dst.) diekstrak ke nativeLibraryDir supaya bisa dieksekusi.
        jniLibs { useLegacyPackaging = true }
    }
}
