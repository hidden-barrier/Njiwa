plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val debugApiUrl = providers.gradleProperty("NJIWA_API_URL")
    .orElse(providers.environmentVariable("NJIWA_API_URL"))
    .orElse("http://10.0.2.2:2000")
    .get()
val releaseApiUrl = providers.gradleProperty("NJIWA_RELEASE_API_URL")
    .orElse(providers.environmentVariable("NJIWA_RELEASE_API_URL"))
    .orElse("https://api.example.com")
    .get()
require(releaseApiUrl.startsWith("https://")) {
    "Release builds require an HTTPS NJIWA_API_URL."
}

fun quotedBuildConfig(value: String) = "\"${value.replace("\\", "\\\\").replace("\"", "\\\"")}\""

android {
    namespace = "com.hiddenbarrier.njiwa"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.hiddenbarrier.njiwa"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1.0"
        buildConfigField("String", "API_BASE_URL", quotedBuildConfig(debugApiUrl))
    }

    buildTypes {
        debug {
            buildConfigField("String", "API_BASE_URL", quotedBuildConfig(debugApiUrl))
        }
        release {
            isMinifyEnabled = true
            buildConfigField("String", "API_BASE_URL", quotedBuildConfig(releaseApiUrl))
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2025.01.00"))
    implementation("androidx.activity:activity-compose:1.10.0")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    implementation("io.coil-kt:coil-compose:2.7.0")
}
