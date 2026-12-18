plugins {
    id("com.android.application")
}

android {
    namespace = "io.github.tonytangdev.pasteport"
    compileSdk = 36

    defaultConfig {
        applicationId = "io.github.tonytangdev.pasteport"
        minSdk = 29
        targetSdk = 36
        versionCode = 1
        versionName = "0.1"
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
}
