# Luxeora iOS app

The native iOS client is in `ios/` and uses SwiftUI. It supports product browsing,
email-verified signup and login, cart quantity changes, checkout, buyer order
history and cancellation, seller listings, and sales status updates.

## Open in Xcode

Open `ios/Luxeora.xcodeproj` on macOS with Xcode 16 or newer. Select an iOS 17+
simulator or device, set a signing team, and build.

Set the API URL in Xcode build settings:

```text
NJIWA_API_URL=https://api.example.com
```

For local development, use `http://localhost:2000` with the API running on the
Mac. Release builds should use an HTTPS API URL and an App Transport Security
exception should not be added for production.

Access tokens are stored in the iOS Keychain with
`kSecAttrAccessibleWhenUnlockedThisDeviceOnly`.
