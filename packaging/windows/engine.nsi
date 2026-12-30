Target amd64-unicode
SetCompressor zlib
RequestExecutionLevel user
Name "MinFrame"
OutFile "$%MF_OUT%"
SilentInstall silent
AutoCloseWindow true
CRCCheck force
AllowSkipFiles off
SetOverwrite off
VIProductVersion "$%MF_NUMERIC%"
VIAddVersionKey /LANG=1033 "ProductName" "MinFrame"
VIAddVersionKey /LANG=1033 "ProductVersion" "$%MF_VERSION%"
VIAddVersionKey /LANG=1033 "FileVersion" "$%MF_VERSION%"
VIAddVersionKey /LANG=1033 "FileDescription" "MinFrame installation engine"
VIAddVersionKey /LANG=1033 "LegalCopyright" "DDRMin"

!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\DDRMin.MinFrame"
!define CLASSES "Software\Classes"
!define CAP "Software\DDRMin\MinFrame\Capabilities"
!define VERB "DDRMin.MinFrame"
!define PROG "DDRMin.MinFrame.Media"

!macro Media EXT
  ClearErrors
  StrCmp $3 1 0 +5
    WriteRegStr HKCU "${CAP}\FileAssociations" ".${EXT}" "${PROG}"
    WriteRegStr HKCU "${CLASSES}\.${EXT}\OpenWithProgids" "${PROG}" ""
    IfErrors fail
    Goto +3
  StrCmp $R1 1 0 +2
  DeleteRegValue HKCU "${CLASSES}\.${EXT}\OpenWithProgids" "${PROG}"
  ClearErrors
  StrCmp $4 1 0 +6
    WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\${VERB}" "" "Play with MinFrame"
    WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\${VERB}" "Icon" '$\"$INSTDIR\minframe.exe$\",0'
    WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\${VERB}\command" "" '$\"$INSTDIR\minframe.exe$\" -- $\"%1$\"'
    IfErrors fail
    Goto +3
  StrCmp $R2 1 0 +2
  DeleteRegKey HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\${VERB}"
!macroend

Section
  SetRegView 64
  SetShellVarContext current
  SetErrorLevel 1603
  ReadEnvStr $0 MF_OPERATION
  StrCmp $0 cleanup cleanup
!ifndef MAINTENANCE
  StrCmp $0 extract 0 shell
  ClearErrors
  SetOutPath "$INSTDIR"
  File "$%MF_STAGE%\*.*"
  IfErrors fail done
shell:
!endif
  ReadEnvStr $1 MF_OPTIONS
  ReadEnvStr $2 MF_OLD
  ReadEnvStr $5 MF_DISPLAY
  StrCmp $0 register +2
  StrCmp $0 remove 0 fail
  StrCpy $R1 $2 1 1
  StrCpy $R2 $2 1 2
  StrCpy $3 $1 1 1
  StrCpy $4 $1 1 2
  StrCpy $6 $2 1 0
  StrCpy $7 $1 1 0
  StrCmp $6 1 0 +2
    Delete "$DESKTOP\MinFrame.lnk"
  StrCmp $3 1 associate
  StrCmp $R1 1 0 types
    DeleteRegValue HKCU "Software\RegisteredApplications" "MinFrame"
    DeleteRegKey HKCU "${CAP}"
    DeleteRegKey /ifempty HKCU "Software\DDRMin\MinFrame"
    DeleteRegKey /ifempty HKCU "Software\DDRMin"
    DeleteRegKey HKCU "${CLASSES}\${PROG}"
    Goto types
associate:
  ClearErrors
  WriteRegStr HKCU "Software\RegisteredApplications" "MinFrame" "${CAP}"
  WriteRegStr HKCU "${CAP}" "ApplicationName" "MinFrame"
  WriteRegStr HKCU "${CAP}" "ApplicationDescription" "Play local video and audio"
  WriteRegStr HKCU "${CAP}" "ApplicationIcon" '$\"$INSTDIR\minframe.exe$\",0'
  WriteRegStr HKCU "${CLASSES}\${PROG}" "" "MinFrame media"
  WriteRegStr HKCU "${CLASSES}\${PROG}\DefaultIcon" "" '$\"$INSTDIR\minframe.exe$\",0'
  WriteRegStr HKCU "${CLASSES}\${PROG}\shell\open\command" "" '$\"$INSTDIR\minframe.exe$\" -- $\"%1$\"'
  IfErrors fail
types:
  !include "$%MF_TYPES%"
  ClearErrors
  StrCmp $0 remove remove
  SetOutPath "$INSTDIR"
  CreateShortcut "$SMPROGRAMS\MinFrame.lnk" "$INSTDIR\minframe.exe"
  StrCmp $7 1 0 +2
    CreateShortcut "$DESKTOP\MinFrame.lnk" "$INSTDIR\minframe.exe"
  WriteRegStr HKCU "${ARP}" "DisplayName" "MinFrame"
  WriteRegStr HKCU "${ARP}" "Publisher" "DDRMin"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "$5"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "Options" "$1"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" '$\"$INSTDIR\minframe.exe$\",0'
  WriteRegStr HKCU "${ARP}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
  WriteRegStr HKCU "${ARP}" "QuietUninstallString" '$\"$INSTDIR\Uninstall.exe$\" /S'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  IfErrors fail done
remove:
  Delete "$SMPROGRAMS\MinFrame.lnk"
  DeleteRegKey HKCU "${ARP}"
  IfErrors fail done
cleanup:
  ; Only the running maintenance host remains in the retired folder.
  StrCpy $8 100
retry:
  ClearErrors
  Delete "$INSTDIR\Uninstall.exe"
  IfErrors 0 cleaned
  Sleep 100
  IntOp $8 $8 - 1
  StrCmp $8 0 fail retry
cleaned:
  RMDir "$INSTDIR"
done:
  SetErrorLevel 0
fail:
SectionEnd
