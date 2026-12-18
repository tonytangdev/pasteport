plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// A release build is told its version by the tag it is built from; any other
// build is nobody's update, so its version does not matter.
val releaseVersion: String? = providers.gradleProperty("releaseVersion").orNull

// Android installs an update only when this number grows, so it follows the version.
fun versionCodeOf(version: String): Int {
    val parts = Regex("""(\d+)\.(\d{1,2})\.(\d{1,2})""").matchEntire(version)
    requireNotNull(parts) { "a release version looks like 1.2.3, with at most 99 in the last two places: $version" }
    val (major, minor, patch) = parts.destructured
    return major.toInt() * 10_000 + minor.toInt() * 100 + patch.toInt()
}

android {
    namespace = "io.github.tonytangdev.phonepaste"
    compileSdk = 36

    defaultConfig {
        applicationId = "io.github.tonytangdev.phonepaste"
        minSdk = 29
        targetSdk = 36
        versionCode = releaseVersion?.let(::versionCodeOf) ?: 1
        versionName = releaseVersion ?: "dev"
    }

    buildFeatures {
        compose = true
    }

    buildTypes {
        release {
            // Leaves out what the app does not use of Compose, which is most of it.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }

    // The examples both halves must agree on; the desktop tests read them too.
    sourceSets.getByName("test").resources.directories.add("../../protocol")

    lint {
        // The gate: every warning fails the build. To silence a check, list it
        // in app/lint.xml with a written reason. See AGENTS.md.
        warningsAsErrors = true
        abortOnError = true
        checkAllWarnings = true
        checkTestSources = true
        checkDependencies = true
        lintConfig = file("lint.xml")
    }
}

kotlin {
    compilerOptions {
        allWarningsAsErrors = true
    }
}

// ktlint (formatting) and detekt (code smells) run as plain command-line tools
// rather than Gradle plugins, so they do not depend on the Android plugin's
// internals and keep working when it is upgraded.
val ktlint: Configuration = configurations.create("ktlint")
val detekt: Configuration = configurations.create("detekt")

dependencies {
    // The toolkit for the screens, without the Material library: the app has a look of its own.
    implementation("androidx.activity:activity-compose:1.12.4")
    implementation("androidx.compose.foundation:foundation:1.11.4")

    testImplementation("junit:junit:4.13.2")

    ktlint("com.pinterest.ktlint:ktlint-cli:1.8.0") {
        attributes {
            attribute(Bundling.BUNDLING_ATTRIBUTE, objects.named(Bundling.EXTERNAL))
        }
    }
    detekt("io.gitlab.arturbosch.detekt:detekt-cli:1.23.8")
}

val kotlinSources = listOf("src/**/*.kt", "*.kts", "../*.kts")

tasks.register<JavaExec>("ktlintCheck") {
    group = "verification"
    description = "Checks that Kotlin code is formatted."
    classpath = ktlint
    mainClass = "com.pinterest.ktlint.Main"
    args = kotlinSources
}

tasks.register<JavaExec>("ktlintFormat") {
    group = "formatting"
    description = "Formats Kotlin code."
    classpath = ktlint
    mainClass = "com.pinterest.ktlint.Main"
    jvmArgs("--add-opens=java.base/java.lang=ALL-UNNAMED")
    args = listOf("--format") + kotlinSources
}

tasks.register<JavaExec>("detekt") {
    group = "verification"
    description = "Checks Kotlin code for smells."
    classpath = detekt
    mainClass = "io.gitlab.arturbosch.detekt.cli.Main"
    args =
        listOf(
            "--input",
            file("src").path,
            "--config",
            file("detekt.yml").path,
            "--build-upon-default-config",
            "--base-path",
            rootDir.path,
        )
}
