; ERA Office NSIS hooks — Windows 10 1809 (build 17763)+ / Windows 11.
; Wired via bundle.windows.nsis.installerHooks in tauri.conf.json.

!macro NSIS_HOOK_PREINSTALL
  Push $0
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows NT\CurrentVersion" CurrentBuildNumber
  StrCmp $0 "" era_os_too_old
  IntCmp $0 17763 era_os_ok era_os_too_old era_os_ok
  era_os_too_old:
    MessageBox MB_OK|MB_ICONSTOP "ERA Office requires Windows 10 version 1809 (build 17763) or later, or Windows 11.$\r$\nThis PC reports Windows build $0."
    Abort
  era_os_ok:
  Pop $0
!macroend
