!include "MUI2.nsh"

Name "Cymatix"
!define APP_NAME "Cymatix"
!define APP_VERSION "4.4.0"
!define PUBLISHER "FHasan (TWIN)"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Cymatix"

OutFile "/working_dir/c_eadb5d8935531d55/artifacts/file_generation/ttl=63d/output/Cymatix-Native-Setup-4.4.0.exe"
InstallDir "$LOCALAPPDATA\Cymatix"
InstallDirRegKey HKCU "${UNINST_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "assets\icon.ico"
!define MUI_UNICON "assets\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\cymatix.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Cymatix"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
  MessageBox MB_YESNO|MB_ICONQUESTION "Are you sure you want to trust FHasan (TWIN) with this installation?" IDYES +2
    Abort
FunctionEnd

Section "Install"
  SetOutPath "$INSTDIR"
  File "target\x86_64-pc-windows-gnu\release\cymatix.exe"

  CreateDirectory "$SMPROGRAMS\Cymatix"
  CreateShortcut "$SMPROGRAMS\Cymatix\Cymatix.lnk" "$INSTDIR\cymatix.exe"
  CreateShortcut "$DESKTOP\Cymatix.lnk" "$INSTDIR\cymatix.exe"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME} (Pure Native)"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\cymatix.exe"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\cymatix.exe"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\Cymatix\Cymatix.lnk"
  RMDir "$SMPROGRAMS\Cymatix"
  Delete "$DESKTOP\Cymatix.lnk"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINST_KEY}"
SectionEnd
