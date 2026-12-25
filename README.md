# Tuner

An open-string tuner for violin, viola, cello, and standard four-string bass,
with a shared [Crux](https://redbadger.github.io/crux/) Rust core, a SolidJS
web app, and a Jetpack Compose Android app.

Choose an instrument, then tap the microphone to begin listening. Bow or
pluck one or more open strings. Each detected string gets a damped pitch dot:
sharp is above the band, flat is below it, and a steady dot turns green within
±2 cents. A fading hollow ring marks where the last pitch landed after a
string falls silent. Tap a note name to play or stop that string’s reference tone.
Playback stops listening; tap the microphone to start listening again.
Audio is processed on the device and is not saved or sent anywhere.

## Setup

Install [mise](https://mise.jdx.dev/getting-started.html), then run from the
repository root:

```sh
mise trust
mise install
mise run android-sdk
```

Review and accept the Android SDK licenses when prompted. Mise pins Rust,
Java, Gradle, Node, and the binding generators. The SDK task installs Android
platform tools, API 36, build-tools 36.0.0, and NDK 29.0.14206865. Native
builds on macOS also require Apple's Command Line Tools.

For web-only setup, use
`mise install rust cargo:wasm-bindgen-cli node npm:vite-plus npm:typescript`
instead of `mise install`, and skip `mise run android-sdk`.

## Web

With Python 3 installed, run `mise run web-serve` and open
[http://localhost:8000](http://localhost:8000). Use `mise run web-dev`
for the Vite Plus development server. `mise run web-build` generates typed
WebAssembly bindings, runs lint and type checks, and builds the static
site in `web/dist/`. Serve it over HTTP(S), with `.wasm` served as
`application/wasm`. The site includes a privacy policy at `/privacy.html`.
The microphone and AudioWorklet require a secure context (HTTPS or localhost).

The [image workflow](.github/workflows/image.yml) is configured to publish
the browser image to `ghcr.io/alasdair-cooper/tuner:latest` on `main` using
the built-in `GITHUB_TOKEN`. It does not deploy the image. To host Tuner on
the VPS, configure a service and deployment trigger in `personal-infra`,
set up its hostname and TLS, and grant the VPS pull access if the package
is private. If the GHCR package already exists, grant this repository write
access in the package’s Actions access settings.

## Android

```sh
mise run android-build
mise exec -- adb install -r android/app/build/outputs/apk/debug/app-debug.apk
mise exec -- adb shell am start -n alasdaircooper.tuner/.MainActivity
```

Use an Android 14+ ARM64 device or an ARM64/x86-64 emulator. Gradle's
`preBuild` runs `mise run android-bindings`: Crux generates Kotlin message
types and BoltFFI packages the native library and Kotlin bridge. Generated
files in `android/generated/` are ignored. For Android Studio, open `android/`
and ensure `mise` is on the IDE's PATH. Use `mise exec -- printenv ANDROID_HOME`
and `mise where java` to locate the configured SDK and JDK.

## Commit conventions

Use Conventional Commit subjects, including for PR titles. Use `feat`, `fix`
or `perf` for changes that should trigger a release proposal; `refactor`,
`build` or `chore` alone do not. Optionally run `mise run git-hooks` for
local feedback; it preserves existing hooks. To validate without installing
the hook, run `.githooks/commit-msg <message-file>`.

In GitHub, use squash merges with **Pull request title** as the default
squash commit message. Once the checks have run, require **Conventional PR
title** and **Android release version** on `main`.

## Android releases

Gradle reads `versionName` and `versionCode` from `android/version.json`.
Tuner starts at `0.1.0` / `1`, independent of Metronome’s release history.
To enable automatic release PRs:

1. Install a GitHub App with access to `alasdair-cooper/tuner` and **Contents**,
   **Pull requests**, and **Issues** repository permissions set to read/write.
2. In **Settings → Secrets and variables → Actions**, set repository
   variable `RELEASE_APP_ID` and repository secret `RELEASE_APP_PRIVATE_KEY`
   (the App’s private-key PEM). The App token lets release PR updates trigger
   the PR checks. Without the App ID, release proposals are skipped.

Release Please updates the changelog and version name. The proposal workflow
increments Android’s version code once, and the PR check verifies that
increment and that the version name matches the manifest.

For signing, create an **`android-signing`** Actions environment restricted
to `main`. Under that environment, set:

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `ANDROID_KEY_ALIAS` | Alias of Tuner’s release key |
| Secret | `ANDROID_KEYSTORE_BASE64` | Base64 of the binary signing keystore |
| Secret | `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| Secret | `ANDROID_KEY_PASSWORD` | Password for the key alias |

Use a dedicated Tuner key and keep a secure backup. If the app has already
been distributed, use its existing signing key so users can update in place.
Do not commit signing material. Review the Android SDK licenses before
enabling the CI job, which accepts them non-interactively.

A push to `main` that changes `android/version.json`, including adding it,
builds, signs, and verifies `tuner.apk`, then publishes it to GitHub Releases
as `v<versionName>`. Set up signing before that push, or rerun the failed
workflow after adding the credentials. To test packaging without publishing,
manually run **Package Android release** on `main` with `publish` unchecked.
Check it to publish a version that does not yet have a tag. Google Play
deployment is not configured.

## Validation

```sh
mise run check          # Rust formatting and Clippy
mise run test           # Shared core tests
mise run web-build      # Web lint, type-check, and production build
mise run android-check  # Android lint and JVM tests
mise run android-release-build # Unsigned optimized APK
mise run android-test   # Compose smoke test on a connected device/emulator
```

`shared/` owns the Crux app, serialized bridges, and Kotlin type generator.
`web/` and `android/` own presentation and call the core through WebAssembly
and BoltFFI respectively. The toolchain and packaging follow Metronome,
which uses the Crux 0.20.0 counter example and BoltFFI 0.29.3.
