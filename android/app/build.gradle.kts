plugins {
    id("com.android.application")
}

android {
    namespace = "com.kzen.lanternbound"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.kzen.lanternbound"
        minSdk = 26
        targetSdk = 35
        versionCode = 2
        versionName = "0.2.0-preview"

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    signingConfigs {
        create("release") {
            val ksPath = System.getenv("LANTERN_KEYSTORE_PATH") ?: "../keystore/lanternbound-release.jks"
            storeFile = file(ksPath)
            storePassword = System.getenv("LANTERN_KEYSTORE_PASSWORD") ?: "lanternbound_kestrel_2026"
            keyAlias = System.getenv("LANTERN_KEY_ALIAS") ?: "lanternbound"
            keyPassword = System.getenv("LANTERN_KEY_PASSWORD") ?: "lanternbound_kestrel_2026"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("release")
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}
