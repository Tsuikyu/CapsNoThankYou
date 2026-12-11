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

----

# CapsNoThankYou

Windows 11 x64 向けの Rust 製トレイ常駐アプリです。起動時に CapsLock がオンならオフにし、その後は CapsLock を無効にするか、選んだ別のキーとして入力できます。日本語、英語、韓国語の表示に対応します。追加のクレートは使っていません。

## 実行要件

- Windows 11 x64。
- Microsoft Visual C++ v14 再頒布可能パッケージ (x64)。この実行ファイルは `VCRUNTIME140.dll` を使用します。既に入っていれば追加インストールは不要です。未インストールの場合は、[Microsoftの最新サポート版ダウンロード案内](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist)からx64版を入れてください。
- Universal CRTはWindows 11に含まれています。アプリ固有のWindows更新プログラムやKBパッチは必要ありません。
- 実行時にRust、.NET、Javaは必要ありません。

## 使い方

1. 配布フォルダーの `CapsNoThankYou.exe` を起動します。
2. 通知領域に表示される「CAPS に禁止マーク」のアイコンを右クリックします。
3. 「表示言語」で Windows の言語に合わせるか、日本語、English、한국어を選びます。
4. 「CapsLockの割り当て」で無効化、Esc、Ctrl、Shift、Alt、Tab、F1〜F12などを選ぶか、「任意のキーを割り当て」でキーを一度押します。任意のキー入力待ちでEscを押すとキャンセルします。
5. 必要なら「ログオン時に自動起動」を選びます。設定とキー割り当ては現在の Windows ユーザーだけに保存されます。
6. 停止するときは、アイコンのメニューから「終了」を選びます。終了後は CapsLock キーが通常どおり動作します。

コマンドラインからもログオン時の自動起動を変更できます。

```powershell
.\CapsNoThankYou.exe --install-startup
.\CapsNoThankYou.exe --uninstall-startup
```

アプリは現在サインイン中のユーザーのデスクトップで動作します。Windows サービスではありません。常駐には通知領域アイコンとキーボードメッセージループを使います。表示言語とキー割り当ては Windows のユーザー別設定に保存されます。

## ビルド

Rust stable と Windows MSVC ターゲットを使います。`.cargo/config.toml` は LLVM の `lld-link.exe` を使う設定です。実行ファイルにもアイコンを埋め込むため、`llvm-rc.exe` または Windows SDK の `rc.exe` が PATH 上にあれば利用します。アイコンの通知領域表示には ICO をアプリへ埋め込んでいます。

```powershell
cargo build --release
```

ビルド結果は `target\release\caps-no-thank-you.exe` に出力されます。

## 注意

- 割り当てが「無効化」のときは、CapsLock の物理入力と他アプリからの入力を遮断します。別のキーを選んだときは、CapsLock を押すとそのキーを入力します。
- 起動時のオフ補正や割り当てキーの送信は、Windows の入力保護により、より高い権限で動作する前面アプリには拒否されることがあります。両アプリを同じ権限で動かしてください。

## ライセンス

このプロジェクトのコード、ドキュメント、アイコン素材はCC0 1.0 Universalの下で提供します。詳細は [LICENSE](LICENSE) を参照してください。

## AI生成に関する表示

This work is AI slop. The creator and all related parties accept no responsibility for any use.

本作品はAIスロップです。ご利用に際して製作者および関係者は一切の責任を負いません。

# CapsNoThankYou

Windows 11 x64용 Rust 트레이 앱입니다. 앱을 시작할 때 CapsLock이 켜져 있으면 끄는 입력을 보냅니다. 실행 중에는 CapsLock을 비활성화하거나 다른 키로 지정할 수 있습니다. UI는 일본어, 영어, 한국어를 지원하며 외부 Rust 크레이트는 사용하지 않습니다.

## 실행 요구 사항

- Windows 11 x64.
- Microsoft Visual C++ v14 재배포 가능 패키지(x64). 이 실행 파일은 `VCRUNTIME140.dll`을 사용합니다. 이미 설치되어 있으면 추가 설치가 필요하지 않습니다. 설치되어 있지 않으면 [Microsoft의 최신 지원 다운로드](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist)에서 x64 패키지를 설치하세요.
- Universal CRT는 Windows 11에 포함되어 있습니다. 앱 전용 Windows 업데이트나 KB 패치는 필요하지 않습니다.
- 앱 실행에는 Rust, .NET, Java가 필요하지 않습니다.

## 사용 방법

1. 패키지 폴더의 CapsNoThankYou.exe를 실행합니다.
2. 빨간 금지 표시가 있는 CAPS 트레이 아이콘을 마우스 오른쪽 버튼으로 클릭합니다.
3. 표시 언어에서 Windows 언어를 따르거나 일본어, 영어, 한국어를 선택합니다.
4. CapsLock 키 할당에서 비활성화, Esc, Ctrl, Shift, Alt, Tab, F1–F12 등을 선택하거나 임의의 키를 선택한 뒤 원하는 키를 한 번 누릅니다. 입력 대기 중 Esc를 누르면 취소됩니다.
5. 로그인 후 앱을 자동 실행하려면 로그인 시 자동 시작을 선택합니다. 언어와 키 할당은 현재 Windows 사용자에 저장됩니다.
6. 앱을 중지하려면 트레이 메뉴에서 종료를 선택합니다. 종료하면 CapsLock 키가 원래대로 동작합니다.

터미널에서도 로그인 시 자동 시작을 설정하거나 해제할 수 있습니다.

    .\CapsNoThankYou.exe --install-startup
    .\CapsNoThankYou.exe --uninstall-startup

앱은 현재 로그인한 사용자의 데스크톱 세션에서 실행됩니다. Windows 서비스가 아니라 트레이 앱입니다.

## 빌드

Windows MSVC 대상의 Rust stable이 필요합니다. .cargo/config.toml은 LLVM lld-link.exe를 사용합니다. 실행 파일에 아이콘을 포함하려면 PATH에서 llvm-rc.exe 또는 Windows SDK rc.exe를 찾을 수 있어야 합니다.

    cargo build --release

빌드 결과는 target\release\caps-no-thank-you.exe에 생성됩니다.

## 참고

포그라운드 앱이 더 높은 권한으로 실행 중이면 Windows 입력 보호로 시작 시 CapsLock을 끄는 입력이나 재할당 키 입력이 차단될 수 있습니다. 두 앱을 같은 권한 수준으로 실행하세요.

## 라이선스

이 프로젝트의 코드, 문서, 아이콘 자료는 CC0 1.0 Universal에 따라 퍼블릭 도메인으로 제공합니다. 자세한 내용은 [LICENSE](LICENSE)를 참조하세요.

## AI 생성 관련 고지

This work is AI slop. The creator and all related parties accept no responsibility for any use.

本作品はAIスロップです。ご利用に際して製作者および関係者は一切の責任を負いません。

## 다운로드 시 안내

Also, since this EXE file is not digitally signed, Windows may display a warning about the publisher after you download it.

また、このexeは署名されていないため、ダウンロード後にWindowsが発行元の警告を表示する場合があります。


## ダウンロード時の注意

Also, since this EXE file is not digitally signed, Windows may display a warning about the publisher after you download it.

また、このexeは署名されていないため、ダウンロード後にWindowsが発行元の警告を表示する場合があります。
