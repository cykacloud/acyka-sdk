import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.dsl.KotlinVersion

plugins {
    id("com.android.library")
    `maven-publish`
    signing
}

group = "cc.acyka"
version = "1.2.0"
description = "Sign in with Acyka on Android: through the installed app, or the browser without it."

android {
    namespace = "cc.acyka.login"
    compileSdk = 37

    defaultConfig {
        minSdk = 23
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }

    // `acykaLoginHost` in the manifest is the app's to fill in. A value for it here is
    // baked into the library, and every app that takes it answers at that address.

    publishing {
        singleVariant("release") {
            withSourcesJar()
        }
    }
}

kotlin {
    explicitApi()
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_11)
        // An app two Kotlins behind can still read this library.
        languageVersion.set(KotlinVersion.KOTLIN_2_2)
        apiVersion.set(KotlinVersion.KOTLIN_2_2)
    }
}

dependencies {
    // Not the newest on purpose: a library that asks for the newest makes every
    // app that takes it move its own compileSdk first.
    api("androidx.activity:activity:1.9.3")
    implementation("androidx.browser:browser:1.8.0")

    testImplementation("junit:junit:4.13.2")
    // Android's own is an empty shell in a test on a laptop
    testImplementation("org.json:json:20250517")
}

publishing {
    publications {
        register<MavenPublication>("maven") {
            artifactId = "login-android"
            afterEvaluate { from(components["release"]) }
            pom {
                name.set("Sign in with Acyka for Android")
                description.set(project.description)
                url.set("https://acyka.dev")
                licenses {
                    license {
                        name.set("MIT")
                        url.set("https://opensource.org/licenses/MIT")
                    }
                }
                developers {
                    developer {
                        name.set("acyka")
                        url.set("https://acyka.cc")
                    }
                }
                scm {
                    url.set("https://acyka.dev")
                }
            }
        }
    }
    repositories {
        maven {
            name = "central"
            url = uri("https://ossrh-staging-api.central.sonatype.com/service/local/staging/deploy/maven2/")
            credentials {
                username = System.getenv("MAVEN_CENTRAL_USERNAME")
                password = System.getenv("MAVEN_CENTRAL_PASSWORD")
            }
        }
    }
}

signing {
    // as in packages/kotlin: the key is in CI and nowhere else
    val key = System.getenv("MAVEN_GPG_KEY")
    val password = System.getenv("MAVEN_GPG_PASSWORD")
    if (key != null && password != null) {
        useInMemoryPgpKeys(key, password)
        sign(publishing.publications["maven"])
    }
}
