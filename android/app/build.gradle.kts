import groovy.json.JsonSlurper

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val appVersion = JsonSlurper().parseText(
    providers.fileContents(rootProject.layout.projectDirectory.file("version.json")).asText.get()
) as Map<*, *>

android {
    namespace = "alasdaircooper.tuner"
    compileSdk = 36
    buildToolsVersion = "36.0.0"
    // Match mise and BoltFFI so AGP can strip the packaged native libraries.
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "alasdaircooper.tuner"
        minSdk = 34
        targetSdk = 36
        versionCode = appVersion["versionCode"] as Int
        versionName = appVersion["versionName"] as String
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlin {
        compilerOptions {
            jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
        }
    }
    buildFeatures {
        compose = true
    }
    sourceSets {
        getByName("main") {
            java.srcDir("../generated/kotlin")
            jniLibs.srcDir("../generated/jniLibs")
        }
    }
}

// Keep Cargo's dependency tracking as the source of truth. Running this for every
// build avoids silently packaging stale Rust code after an edit to the core.
val generateCore by tasks.registering(Exec::class) {
    description = "Build Rust and generate the Kotlin interface through mise"
    workingDir(rootProject.projectDir.parentFile)
    commandLine("mise", "run", "android-bindings")
}
tasks.named("preBuild") {
    dependsOn(generateCore)
}

dependencies {
    implementation("androidx.activity:activity-compose:1.12.3")
    implementation(platform("androidx.compose:compose-bom:2026.01.01"))
    implementation("androidx.compose.material3:material3")

    androidTestImplementation(platform("androidx.compose:compose-bom:2026.01.01"))
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    // Android 17 removed InputManager.getInstance, used by Espresso 3.7.
    androidTestImplementation("androidx.test.espresso:espresso-core:3.8.0-alpha04")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
