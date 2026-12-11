# CapsNoThankYou

A Rust tray app for Windows 11 x64. If CapsLock is on when the app starts, it sends an off correction. While running, CapsLock can be disabled or mapped to another key. The UI is available in Japanese, English, and Korean. No external Rust crates are used.

## Runtime requirements

- Windows 11 x64.
- Microsoft Visual C++ v14 Redistributable (x64). This executable uses `VCRUNTIME140.dll`. If it is already installed, no extra installation is needed. Otherwise, install the x64 package from [Microsoft's latest supported downloads](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist).
- The Universal CRT is included with Windows 11. No app-specific Windows update or KB patch is required.
- Rust, .NET, and Java are not required to run the app.

## Use

1. Run CapsNoThankYou.exe from the package folder.
2. Right-click the CAPS tray icon with the red prohibition mark.
3. Under Language, follow the Windows language or choose Japanese, English, or Korean.
4. Under Assign CapsLock to, choose Disabled, Esc, Ctrl, Shift, Alt, Tab, F1–F12, or choose any key and press it once. Press Esc while waiting to cancel.
5. Choose Start automatically at sign-in if you want the app to launch after you sign in. The language and key mapping are saved for the current Windows user.
6. Choose Exit from the tray menu to stop the app and restore the normal CapsLock key.

You can also change sign-in startup from a terminal:

    .\CapsNoThankYou.exe --install-startup
    .\CapsNoThankYou.exe --uninstall-startup

The app runs in the current signed-in user's desktop session. It is a tray app, not a Windows service.

## Build

Use stable Rust with the Windows MSVC target. The .cargo/config.toml file selects LLVM lld-link.exe. To embed the executable icon, the build also uses llvm-rc.exe or Windows SDK rc.exe if available on PATH.

    cargo build --release

The executable is written to target\release\caps-no-thank-you.exe.

## Note

If the foreground app is running with higher privileges, Windows may block the startup correction or remapped key input. Run both apps at the same privilege level.

## License

The code, documentation, and icon assets in this project are dedicated to the public domain under CC0 1.0 Universal. See [LICENSE](LICENSE).

## AI-generated content notice

This work is AI slop. The creator and all related parties accept no responsibility for any use.

本作品はAIスロップです。ご利用に際して製作者および関係者は一切の責任を負いません。

## Download warning

Also, since this EXE file is not digitally signed, Windows may display a warning about the publisher after you download it.

また、このexeは署名されていないため、ダウンロード後にWindowsが発行元の警告を表示する場合があります。
