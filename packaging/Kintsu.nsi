!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "Sections.nsh"

Unicode true
SetCompressor /SOLID lzma

!define APP_NAME "Kintsu"
!define APP_VERSION "0.1.0"
!define APP_VERSION_FULL "0.1.0.0"
!define APP_EXE "kintsu.exe"
!define APP_PUBLISHER "Kintsu"
!define APP_URL "https://github.com/rishabhx29/Kintsu"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
!define WEBVIEW2_CLIENT_GUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "..\dist\Kintsu-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\${APP_NAME}"
InstallDirRegKey HKCU "Software\${APP_NAME}" "InstallDir"
RequestExecutionLevel user
BrandingText "${APP_NAME} ${APP_VERSION} · Local Screenshot Search"

VIProductVersion "${APP_VERSION_FULL}"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} Installer"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"

; --- Modern UI 2 Branding ---
!define MUI_ICON "..\crates\app\icons\icon.ico"
!define MUI_UNICON "..\crates\app\icons\icon.ico"

!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "assets\header.bmp"
!define MUI_HEADERIMAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_HEADERIMAGE_UNBITMAP "assets\header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP_STRETCH AspectFitHeight

!define MUI_WELCOMEFINISHPAGE_BITMAP "assets\welcome.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "assets\welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight

!define MUI_ABORTWARNING

; --- Welcome Page ---
!define MUI_WELCOMEPAGE_TITLE "Welcome to ${APP_NAME} Setup"
!define MUI_WELCOMEPAGE_TEXT "Kintsu finds screenshots and images by the words visible inside them — using Windows OCR completely locally on your PC.$\r$\n$\r$\nNo files leave your device, no account is needed, and nothing is uploaded to the cloud.$\r$\n$\r$\nClick Next to review on-device setup and install ${APP_NAME}."
!insertmacro MUI_PAGE_WELCOME

; --- Custom Onboarding / Readiness Page ---
Page custom OnboardingPageCreate

; --- License Page ---
!define MUI_LICENSEPAGE_CHECKBOX
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"

; --- Components Page ---
!define MUI_COMPONENTSPAGE_SMALLDESC
!insertmacro MUI_PAGE_COMPONENTS

; --- Install Location Page ---
!insertmacro MUI_PAGE_DIRECTORY

; --- Install Progress Page ---
!insertmacro MUI_PAGE_INSTFILES

; --- Finish Page ---
!define MUI_FINISHPAGE_TITLE "${APP_NAME} is ready"
!define MUI_FINISHPAGE_TEXT "${APP_NAME} ${APP_VERSION} has been installed on your computer.$\r$\n$\r$\nClick Finish to close setup, or launch ${APP_NAME} right away and choose your screenshot folder."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME} now"
!define MUI_FINISHPAGE_LINK "View ${APP_NAME} on GitHub"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"
!insertmacro MUI_PAGE_FINISH

; --- Uninstaller Pages ---
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

; --- Onboarding Custom Page State ---
Var OnboardingDialog
Var WebView2Version
Var BoldFont

Function DetectWebView2
  StrCpy $WebView2Version ""
  ReadRegStr $WebView2Version HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_CLIENT_GUID}" "pv"
  ${If} $WebView2Version == ""
    ReadRegStr $WebView2Version HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_CLIENT_GUID}" "pv"
  ${EndIf}
  ${If} $WebView2Version == ""
    SetRegView 64
    ReadRegStr $WebView2Version HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_CLIENT_GUID}" "pv"
    SetRegView 32
  ${EndIf}
FunctionEnd

Function OnboardingPageCreate
  !insertmacro MUI_HEADER_TEXT "How ${APP_NAME} works" "Local-first screenshot search && system readiness"

  nsDialogs::Create 1018
  Pop $OnboardingDialog
  ${If} $OnboardingDialog == error
    Abort
  ${EndIf}

  CreateFont $BoldFont "$(^Font)" "$(^FontSize)" "700"

  ; Section 1: First-run workflow
  ${NSD_CreateGroupBox} 0 0 100% 72u "Getting started in 3 steps"
  Pop $0

  ${NSD_CreateLabel} 12u 15u 92% 14u "1. Choose a folder — Pick any folder of PNG, JPG, WEBP, BMP, GIF or TIFF images."
  Pop $0
  ${NSD_CreateLabel} 12u 32u 92% 14u "2. Local Windows OCR — Kintsu reads visible text on your PC in memory."
  Pop $0
  ${NSD_CreateLabel} 12u 49u 92% 14u "3. Search && reveal — Find screenshots by words and open them in Explorer."
  Pop $0

  ; Section 2: System readiness check
  ${NSD_CreateGroupBox} 0 78u 100% 56u "System readiness"
  Pop $0

  Call DetectWebView2
  ${If} $WebView2Version != ""
    ${NSD_CreateLabel} 12u 94u 92% 13u "WebView2 Runtime: Ready (version $WebView2Version)"
    Pop $1
    SetCtlColors $1 0x154b43 transparent
    SendMessage $1 ${WM_SETFONT} $BoldFont 0
  ${Else}
    ${NSD_CreateLabel} 12u 94u 92% 13u "WebView2 Runtime: Not detected (required by Windows desktop shell)"
    Pop $1
    SetCtlColors $1 0x9e351d transparent
    SendMessage $1 ${WM_SETFONT} $BoldFont 0
  ${EndIf}

  ${NSD_CreateLabel} 12u 110u 92% 18u "Windows OCR: Uses your Windows language pack (Settings > Time && language)."
  Pop $0

  nsDialogs::Show
FunctionEnd

Function EnsureAppClosed
  retry_check:
  FindWindow $0 "" "Kintsu — Find words in images"
  ${If} $0 != 0
    IfSilent +4 0
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP_NAME} is currently running.$\r$\n$\r$\nPlease close ${APP_NAME} and click Retry to continue." IDRETRY retry_check
    Abort
  ${EndIf}
FunctionEnd

Function un.EnsureAppClosed
  retry_un_check:
  FindWindow $0 "" "Kintsu — Find words in images"
  ${If} $0 != 0
    IfSilent +4 0
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP_NAME} is currently running.$\r$\n$\r$\nPlease close ${APP_NAME} and click Retry to uninstall." IDRETRY retry_un_check
    Abort
  ${EndIf}
FunctionEnd

; --- Installer Sections ---
Section "${APP_NAME} Desktop App" SEC_CORE
  SectionIn RO
  Call EnsureAppClosed

  SetOutPath "$INSTDIR"
  File "..\target\release\${APP_EXE}"
  File "..\target\release\WebView2Loader.dll"

  WriteRegStr HKCU "Software\${APP_NAME}" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Register in Windows Installed Apps / Add or Remove Programs
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
SectionEnd

Function .onInstSuccess
  System::Call 'shell32::SHChangeNotify(i 0x00002000, i 0x0005, t "$INSTDIR\${APP_EXE}", p 0)'
  System::Call 'shell32::SHChangeNotify(i 0x00002000, i 0x0005, t "$DESKTOP\${APP_NAME}.lnk", p 0)'
  System::Call 'shell32::SHChangeNotify(i 0x00002000, i 0x0005, t "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk", p 0)'
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  IfFileExists "$SYSDIR\ie4uinit.exe" 0 +2
    ExecWait '"$SYSDIR\ie4uinit.exe" -show'
FunctionEnd

Section "Start Menu Shortcut" SEC_STARTMENU
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
SectionEnd

Section "Desktop Shortcut" SEC_DESKTOP
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
SectionEnd

; --- Section Descriptions ---
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_CORE} "Installs the ${APP_NAME} executable, WebView2 loader, and uninstaller."
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_STARTMENU} "Adds ${APP_NAME} and an uninstaller link to your Start Menu."
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_DESKTOP} "Places a ${APP_NAME} shortcut on your Desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; --- Uninstaller Section ---
Section "Uninstall"
  Call un.EnsureAppClosed

  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  Delete "$DESKTOP\${APP_NAME}.lnk"

  DeleteRegKey HKCU "Software\${APP_NAME}"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"

  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
