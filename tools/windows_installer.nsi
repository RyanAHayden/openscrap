; The Windows installer. tools/package_windows.py runs this with makensis and passes:
;   VERSION   openscrap's version, as in Cargo.toml
;   NUMBERS   the same as four numbers, as Windows wants it
;   FILES     the folder with the files to install
;   SIZE_KB   how much they take on the disk
;   OUT       the installer to write
;   TERMS     Microsoft's terms, to accept before installing. Only given when Microsoft's DLLs are in FILES
;
; It installs for the current user only, so it needs no admin rights. Every file is named here twice: where it is
; installed, and where it is removed. tests/windows_installer.rs checks both lists against the package. A file that a
; later version no longer has must stay in the uninstall list, for people who install over an older version.

Unicode true
SetCompressor /SOLID lzma
ManifestDPIAware true
RequestExecutionLevel user

!include LogicLib.nsh
!include MUI2.nsh
!include x64.nsh

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\openscrap"

Name "openscrap"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\openscrap"
; An update goes where the version before it is.
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"

VIProductVersion "${NUMBERS}"
VIAddVersionKey "ProductName" "openscrap"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "openscrap installer"
VIAddVersionKey "LegalCopyright" "The openscrap project"

!ifdef TERMS
  !define MUI_PAGE_HEADER_TEXT "Microsoft's terms"
  !define MUI_PAGE_HEADER_SUBTEXT "openscrap comes with two files made by Microsoft. They have their own terms."
  !define MUI_LICENSEPAGE_TEXT_TOP "These terms are for dxcompiler.dll and dxil.dll, which openscrap draws pages with."
  !define MUI_LICENSEPAGE_TEXT_BOTTOM "To install openscrap, accept Microsoft's terms for these two files."
  !insertmacro MUI_PAGE_LICENSE "${TERMS}"
!endif
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\openscrap.exe"
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "This removes the program. Your scrapbooks and your settings are kept."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Windows lets nobody write to a program that is running. Found out before any file is changed.
!macro STOP_WHILE_OPEN
  ${If} ${FileExists} "$INSTDIR\openscrap.exe"
    ${Do}
      ClearErrors
      FileOpen $0 "$INSTDIR\openscrap.exe" a
      ${IfNot} ${Errors}
        FileClose $0
        ${ExitDo}
      ${EndIf}
      ${If} ${Cmd} `MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "openscrap is open. Close it, then choose Retry." /SD IDCANCEL IDCANCEL`
        Abort "openscrap is open. Nothing was changed."
      ${EndIf}
    ${Loop}
  ${EndIf}
!macroend

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "openscrap needs a 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Section "openscrap"
  !insertmacro STOP_WHILE_OPEN

  !ifdef TERMS
    SetOutPath "$INSTDIR\licenses\DirectX Shader Compiler"
    File "${FILES}/licenses/DirectX Shader Compiler/LICENCE-MIT.txt"
    File "${FILES}/licenses/DirectX Shader Compiler/LICENSE-LLVM.txt"
    File "${FILES}/licenses/DirectX Shader Compiler/LICENSE-MS.txt"
    File "${FILES}/licenses/DirectX Shader Compiler/README.txt"
    File "${FILES}/licenses/DirectX Shader Compiler/ThirdPartyNotices.txt"
    SetOutPath "$INSTDIR"
    File "${FILES}/dxcompiler.dll"
    File "${FILES}/dxil.dll"
  !endif
  ; Last, so that the Start menu entry starts the program in this folder.
  SetOutPath "$INSTDIR"
  File "${FILES}/LICENSE.txt"
  File "${FILES}/LIBRARY-LICENSES.txt"
  File "${FILES}/openscrap.exe"

  CreateShortcut "$SMPROGRAMS\openscrap.lnk" "$INSTDIR\openscrap.exe"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "openscrap"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\openscrap.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "The openscrap project"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" ${SIZE_KB}
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

; Removes only what the installer put there, each by its name. The user's openscrap documents folder and settings are
; left alone, and so is anything they put in the program's folder.
Section "Uninstall"
  !insertmacro STOP_WHILE_OPEN

  Delete "$INSTDIR\openscrap.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\LIBRARY-LICENSES.txt"
  Delete "$INSTDIR\dxcompiler.dll"
  Delete "$INSTDIR\dxil.dll"
  Delete "$INSTDIR\licenses\DirectX Shader Compiler\LICENCE-MIT.txt"
  Delete "$INSTDIR\licenses\DirectX Shader Compiler\LICENSE-LLVM.txt"
  Delete "$INSTDIR\licenses\DirectX Shader Compiler\LICENSE-MS.txt"
  Delete "$INSTDIR\licenses\DirectX Shader Compiler\README.txt"
  Delete "$INSTDIR\licenses\DirectX Shader Compiler\ThirdPartyNotices.txt"
  RMDir "$INSTDIR\licenses\DirectX Shader Compiler"
  RMDir "$INSTDIR\licenses"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\openscrap.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
