# Mobile builds

Both hosts target ARM64 devices. Open a photo, drag to mask missed areas, then save a full-resolution PNG.

## Android

Install JDK 17, Gradle 8.9, Android SDK 35 and the NDK. Set `ANDROID_HOME` and `ANDROID_NDK_HOME` to the SDK and NDK directories.

```sh
rustup target add aarch64-linux-android
gradle -p src/infrastructure/android assembleDebug
```

## iOS

Install Xcode and XcodeGen. Generate the project, choose a signing team in Xcode and run on an iOS 16+ device.

```sh
rustup target add aarch64-apple-ios
cd src/infrastructure/ios
xcodegen generate
open AutoMosaic.xcodeproj
```
