plugins {
    id("com.android.application")
}

// Yours, from console.acyka.dev. Given on the command line here, so that the
// example has nobody's in it:
//   ./gradlew :example:installDebug -Pacyka.clientId=… -Pacyka.loginHost=app100001.login.acyka.dev
val clientId = providers.gradleProperty("acyka.clientId").getOrElse("YOUR_CLIENT_ID")
val loginHost = providers.gradleProperty("acyka.loginHost").getOrElse("app100001.login.acyka.dev")

android {
    namespace = "cc.acyka.example"
    compileSdk = 37

    defaultConfig {
        applicationId = "cc.acyka.example"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "1.0"

        // the App URL without https://
        manifestPlaceholders["acykaLoginHost"] = loginHost
        buildConfigField("String", "ACYKA_CLIENT_ID", "\"$clientId\"")
    }

    buildFeatures {
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":login"))
    implementation("androidx.activity:activity-ktx:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
}
