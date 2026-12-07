@echo off
chcp 65001 >nul
cd /d "%~dp0"

echo [1/6] Сборка Rust-библиотеки (cargo ndk)...
cargo ndk -t arm64-v8a -o android/jniLibs build --manifest-path ../../Cargo.toml --release

:: Сброс ANSI-цветов и установка стандартного белого текста на чёрном фоне
for /f %%A in ('echo prompt $E^| cmd') do set "ESC=%%A"
echo %ESC%[0m
color 07

if errorlevel 1 goto :error

echo [2/6] Сборка APK (Gradle)...
call .\gradlew.bat assembleDebug
if errorlevel 1 goto :error

echo [3/6] Переустановка приложения на устройство...
adb shell am force-stop com.unknownengine
adb uninstall com.unknownengine
adb install .\build\outputs\apk\debug\UnknownEngine-debug.apk
if errorlevel 1 goto :error

echo [4/6] Очистка старых логов и запуск приложения...
adb logcat -c
adb shell am start -n com.unknownengine/android.app.NativeActivity

echo [5/6] Ожидание 5 секунд...
timeout /t 5 /nobreak >nul

echo [6/6] Вывод логов:
adb logcat -s Unknown-Engine:V AndroidRuntime linker DEBUG
pause
exit /b 0

:error
echo %ESC%[0m
color 07
echo.
echo [ОШИБКА] Сборка или установка прервана!
pause
exit /b 1
