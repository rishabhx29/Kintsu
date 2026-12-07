Unicode true
Name "Kintsu"
OutFile "..\dist\Kintsu-Setup-0.1.0.exe"
InstallDir "$LOCALAPPDATA\Kintsu"
InstallDirRegKey HKCU "Software\Kintsu" "InstallDir"
RequestExecutionLevel user

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Kintsu" SEC_MAIN
  SetOutPath "$INSTDIR"
  File "..\target\release\kintsu.exe"
  File "..\target\release\WebView2Loader.dll"
  WriteRegStr HKCU "Software\Kintsu" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Kintsu"
  CreateShortCut "$SMPROGRAMS\Kintsu\Kintsu.lnk" "$INSTDIR\kintsu.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\kintsu.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Kintsu\Kintsu.lnk"
  RMDir "$SMPROGRAMS\Kintsu"
  DeleteRegKey HKCU "Software\Kintsu"
SectionEnd
