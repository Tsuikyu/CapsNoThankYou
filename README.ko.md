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
