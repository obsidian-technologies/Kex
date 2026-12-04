; ===========================================================================
; Kex Programming Language - NSIS installer
;
; Build from the repository root:
;   makensis installer\kex.nsi
;
; The installer is per-machine, adds Kex to the system PATH, registers an
; uninstaller, supports in-place upgrades, and optionally installs the VS Code
; extension when the `code` CLI is available.
; ===========================================================================

Unicode true
SetCompressor /SOLID lzma
SetCompressorDictSize 32
CRCCheck on
XPStyle on
ManifestDPIAware true
RequestExecutionLevel admin

!include "MUI2.nsh"
!include "WinMessages.nsh"
!include "StrFunc.nsh"
${StrStr}
${UnStrRep}

!define APP_NAME "Kex Programming Language"
!define APP_SHORT "Kex"
!define APP_VERSION "1.0.0"
!define APP_PUBLISHER "Obsidian Technology"
!define APP_REGKEY "Software\Obsidian Technology\Kex"
!define APP_UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kex"
!define APP_URL "https://github.com/obsidian-technologies"

Name "${APP_NAME}"
BrandingText "${APP_PUBLISHER}"
OutFile "..\Output\KexSetup-NSIS.exe"
InstallDir "$PROGRAMFILES64\KexEngine"
InstallDirRegKey HKLM "${APP_REGKEY}" "InstallDir"
ShowInstDetails show
ShowUninstDetails show

VIProductVersion "1.0.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileDescription" "Installer for the Kex programming language"
VIAddVersionKey /LANG=1033 "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 ${APP_PUBLISHER}"

!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Install ${APP_NAME}"
!define MUI_WELCOMEPAGE_TEXT "This installer will install ${APP_NAME} ${APP_VERSION}, the Kex engines and standard libraries, examples and the VS Code extension.$\r$\n$\r$\nKex is MIT licensed. Continue to choose the install location and optional components."
!define MUI_FINISHPAGE_RUN "$INSTDIR\kex.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Run Kex"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.md"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Open the Kex README"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Function .onInit
  SetRegView 64
  ReadRegStr $0 HKLM "${APP_UNINSTKEY}" "DisplayVersion"
  StrCmp $0 "" done
  MessageBox MB_OKCANCEL|MB_ICONINFORMATION \
    "${APP_NAME} $0 is already installed.$\r$\n$\r$\nThis setup will upgrade it to ${APP_VERSION}. Continue?" \
    IDOK done
  Abort
  done:
FunctionEnd

Function AddToPath
  SetRegView 64
  ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
  ${StrStr} $1 "$0" "$INSTDIR"
  StrCmp $1 "" 0 done
  StrCmp $0 "" 0 append
  StrCpy $0 "$INSTDIR"
  Goto write
  append:
  StrCpy $0 "$0;$INSTDIR"
  write:
  WriteRegExpandStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" "$0"
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
  done:
FunctionEnd

Function un.RemoveFromPath
  SetRegView 64
  ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
  ${UnStrRep} $1 "$0" ";$INSTDIR" ""
  ${UnStrRep} $1 "$1" "$INSTDIR;" ""
  ${UnStrRep} $1 "$1" "$INSTDIR" ""
  StrCmp $1 "$0" done
  WriteRegExpandStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" "$1"
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
  done:
FunctionEnd

Section "Kex engine (required)" SecCore
  SectionIn RO
  SetRegView 64
  SetOutPath "$INSTDIR"
  File "..\kex\target\release\kex.exe"
  File "..\LICENSE"
  File "..\README.md"

  SetOutPath "$INSTDIR\docs"
  File "..\docs\*.md"

  SetOutPath "$INSTDIR\kexco"
  File /r "..\kexco\*.*"

  SetOutPath "$INSTDIR\magicwand"
  File /r "..\magicwand\*.*"

  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Kex Language"
  CreateShortCut "$SMPROGRAMS\Kex Language\Kex.lnk" "$INSTDIR\kex.exe" "" "$INSTDIR\kex.exe" 0

  WriteRegStr HKLM "${APP_REGKEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "${APP_REGKEY}" "Version" "${APP_VERSION}"

  WriteRegStr HKLM "${APP_UNINSTKEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKLM "${APP_UNINSTKEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKLM "${APP_UNINSTKEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKLM "${APP_UNINSTKEY}" "DisplayIcon" "$INSTDIR\kex.exe,0"
  WriteRegStr HKLM "${APP_UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${APP_UNINSTKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "${APP_UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegStr HKLM "${APP_UNINSTKEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegDWORD HKLM "${APP_UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${APP_UNINSTKEY}" "NoRepair" 1

  Call AddToPath

  IfFileExists "$INSTDIR\kex.exe" core_ok
    MessageBox MB_ICONSTOP "Installation failed: kex.exe was not installed."
    RMDir /r "$INSTDIR"
    Abort
  core_ok:
  IfFileExists "$INSTDIR\kexco\kexco.kx" libs_ok
    MessageBox MB_ICONSTOP "Installation failed: the kexco standard library was not installed."
    RMDir /r "$INSTDIR"
    Abort
  libs_ok:
SectionEnd

Section "Examples" SecExamples
  SetOutPath "$INSTDIR\examples"
  File /r "..\examples\*.*"
SectionEnd

Section "Visual Studio Code extension" SecVSCode
  SetOutPath "$INSTDIR"
  File "..\vscode-extension\kex-lang-1.0.0.vsix"
  nsExec::ExecToStack 'cmd /c where code'
  Pop $0
  StrCmp $0 "0" 0 skip
  nsExec::ExecToLog 'cmd /c code --install-extension "$INSTDIR\kex-lang-1.0.0.vsix" --force'
  skip:
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} "The Kex engine, kexco and magicwand standard libraries, documentation and the uninstaller. Required."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecExamples} "Starter website and desktop application examples."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecVSCode} "Installs the bundled Kex language extension when the VS Code CLI is available."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  SetRegView 64
  Call un.RemoveFromPath

  Delete "$SMPROGRAMS\Kex Language\Kex.lnk"
  RMDir "$SMPROGRAMS\Kex Language"

  DeleteRegKey HKLM "${APP_UNINSTKEY}"
  DeleteRegKey HKLM "${APP_REGKEY}"

  RMDir /r "$INSTDIR"
SectionEnd



