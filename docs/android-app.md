# Luxeora Android app

The native Android client is a Kotlin and Jetpack Compose application in `android/`. It connects to the existing Rust API and currently supports:

- Product browsing, search, and images
- Account signup and login
- Cart quantity changes, removal, and checkout
- Buyer order history, seller contact details, and pending-order cancellation
- Seller listing creation and incoming sales management

Product photo uploads, chat, and password recovery remain web-only. Signup verification is completed through the verification link delivered by email; open it in a browser, then return to the app to log in. Checkout creates orders for sellers; buyers and sellers arrange payment and delivery directly.

## Open and run

Use JDK 17, Gradle 8.9 or newer, Android SDK 35, and an Android 8.0 (API 26) or newer emulator/device. This repository does not include the Gradle wrapper scripts, so generate them once from the `android/` directory before opening the project in Android Studio:

```bash
gradle wrapper --gradle-version 8.9
```

Then open `android/` in Android Studio and allow Gradle sync.

For the Android emulator talking to an API running on the same host, the debug build defaults to `http://10.0.2.2:2000`. Start the API and PostgreSQL on the host first. The debug variant permits cleartext HTTP for local development; release builds disallow cleartext traffic and require an HTTPS API URL.

To use a different debug API address, set `NJIWA_API_URL` in the environment or pass a Gradle property:

```bash
NJIWA_API_URL=https://api.example.com
```

For a local build from the `android/` directory with Gradle installed:

```bash
./gradlew :app:assembleDebug -PNJIWA_API_URL=http://10.0.2.2:2000
```

Release builds default to `https://api.example.com`; set `NJIWA_RELEASE_API_URL` (or `-PNJIWA_RELEASE_API_URL`) to the deployed HTTPS API before producing a release. Release configuration rejects non-HTTPS URLs.

Access tokens are encrypted with an AES-GCM key held by Android Keystore and stored in app-private preferences. App data backup is disabled so the ciphertext is not restored without its device-bound key.
