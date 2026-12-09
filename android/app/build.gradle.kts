plugins {
    id("com.android.application")
}

android {
    namespace = "com.lanternbound.game"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.lanternbound.game"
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
            storeFile = file("../keystore/lanternbound-release.jks")
            storePassword = "lanternbound2026"
            keyAlias = "lanternbound"
            keyPassword = "lanternbound2026"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            isShrinkResources = false
            signingConfig = signingConfigs.getByName("release")
        }
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }
}
