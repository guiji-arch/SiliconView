Unicode true
RequestExecutionLevel user
ManifestDPIAware true
!include "MUI2.nsh"
!include "x64.nsh"
Name "硅基看图"
OutFile "..\dist\SiliconView-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\SiliconView"
SetCompressor /SOLID lzma
!define MUI_ICON "..\assets\Silicon.ico"
!define MUI_UNICON "..\assets\Silicon.ico"
!define CAP "Software\SiliconView\Capabilities"
!define PROG "Software\Classes\SiliconView.Image"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SiliconView"
VIProductVersion "0.2.0.0"
VIAddVersionKey "ProductName" "硅基看图"
VIAddVersionKey "FileDescription" "硅基看图 Windows 安装程序"
VIAddVersionKey "FileVersion" "0.2.0"
VIAddVersionKey "LegalCopyright" "guiji-arch · GPL-3.0-or-later"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "打开 Windows 默认应用设置，选择硅基看图"
!define MUI_FINISHPAGE_RUN_FUNCTION OpenDefaults
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\SiliconView.exe"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "运行硅基看图"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "请在 64 位 Windows 上安装。"
    Abort
  ${EndIf}
  SetRegView 64
FunctionEnd
Function OpenDefaults
  ClearErrors
  ExecShell "open" "ms-settings:defaultapps?registeredAppUser=SiliconView"
  IfErrors 0 done
    ExecShell "open" "ms-settings:defaultapps"
  done:
FunctionEnd
!macro Register EXT
  WriteRegStr HKCU "${CAP}\FileAssociations" ".${EXT}" "SiliconView.Image"
  WriteRegBin HKCU "Software\Classes\.${EXT}\OpenWithProgids" "SiliconView.Image" ""
!macroend
!macro Unregister EXT
  DeleteRegValue HKCU "Software\Classes\.${EXT}\OpenWithProgids" "SiliconView.Image"
!macroend
!macro Formats ACTION
  !insertmacro ${ACTION} jpg
  !insertmacro ${ACTION} jpeg
  !insertmacro ${ACTION} jpe
  !insertmacro ${ACTION} jfif
  !insertmacro ${ACTION} png
  !insertmacro ${ACTION} bmp
  !insertmacro ${ACTION} gif
  !insertmacro ${ACTION} webp
  !insertmacro ${ACTION} tif
  !insertmacro ${ACTION} tiff
  !insertmacro ${ACTION} ico
  !insertmacro ${ACTION} heif
  !insertmacro ${ACTION} heic
  !insertmacro ${ACTION} avif
  !insertmacro ${ACTION} jxr
  !insertmacro ${ACTION} wdp
!macroend
Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\dist\SiliconView.exe"
  File "..\LICENSE"
  File "..\THIRD-PARTY.txt"
  File "..\dist\SiliconView.html"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\硅基看图.lnk" "$INSTDIR\SiliconView.exe"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "硅基看图"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "0.2.0"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "guiji-arch"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\SiliconView.exe,0"
  WriteRegStr HKCU "${PROG}" "" "硅基看图"
  WriteRegStr HKCU "${PROG}\DefaultIcon" "" '"$INSTDIR\SiliconView.exe",0'
  WriteRegStr HKCU "${PROG}\shell\open\command" "" '"$INSTDIR\SiliconView.exe" "%1"'
  WriteRegStr HKCU "${CAP}" "ApplicationName" "硅基看图"
  WriteRegStr HKCU "${CAP}" "ApplicationDescription" "本地浏览、裁剪与转换图片"
  WriteRegStr HKCU "${CAP}" "ApplicationIcon" "$INSTDIR\SiliconView.exe,0"
  !insertmacro Formats Register
  WriteRegStr HKCU "Software\RegisteredApplications" "SiliconView" "${CAP}"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  !insertmacro Formats Unregister
  DeleteRegValue HKCU "Software\RegisteredApplications" "SiliconView"
  DeleteRegKey HKCU "${CAP}"
  DeleteRegKey /ifempty HKCU "Software\SiliconView"
  DeleteRegKey HKCU "${PROG}"
  DeleteRegKey HKCU "${UNKEY}"
  Delete "$SMPROGRAMS\硅基看图.lnk"
  Delete "$INSTDIR\SiliconView.exe"
  Delete "$INSTDIR\SiliconView.html"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
