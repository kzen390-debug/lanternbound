plugins {
    id("com.android.application") version "8.7.2"
}

android {
    namespace = "com.kzen.lanternbound"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.kzen.lanternbound"
        minSdk = 26
        targetSdk = 35
        versionCode = 5
        versionName = "0.3.0-preview"

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    signingConfigs {
        create("release") {
            storeFile = file("../keystore/lanternbound-release.jks")
            storePassword = System.getenv("LANTERN_STORE_PASS") ?: "lanternbound_kestrel_2026"
            keyAlias = "lanternbound"
            keyPassword = System.getenv("LANTERN_KEY_PASS") ?: "lanternbound_kestrel_2026"
        }
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = false
            isShrinkResources = false
            signingConfig = signingConfigs.getByName("release")
        }
        getByName("debug") {
            isDebuggable = true
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}

dependencies {
}
