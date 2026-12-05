cargo ndk -t arm64-v8a -o android/jniLibs build --manifest-path ../../Cargo.toml --release
.\gradlew.bat assembleDebug
adb uninstall com.unknownengine
adb install .\build\outputs\apk\debug\UnknownEngine-debug.apk
adb shell am force-stop com.unknownengine
adb logcat -c
adb shell am start -n com.unknownengine/android.app.NativeActivity
wait 5
adb logcat -d -s AndroidRuntime linker DEBUG
