; Uninstall DeskRelay menghapus aturan firewall sisa sesi yang terputus paksa (LD-1604).
; Aturan normal sudah dihapus skrip elevated saat sesi selesai; ini hanya jaring pengaman.
!macro NSIS_HOOK_POSTUNINSTALL
  nsExec::Exec `powershell.exe -NoProfile -NonInteractive -Command "Get-NetFirewallRule -DisplayName 'DeskRelay-*' -ErrorAction SilentlyContinue | Remove-NetFirewallRule"`
  Pop $0
!macroend
