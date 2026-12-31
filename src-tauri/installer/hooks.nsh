; Kata sambutan Tokki di halaman pertama installer. Bahasanya mengikuti Windows: 1033 Inggris, 1057 Indonesia.
!define MUI_WELCOMEPAGE_TITLE "$(tokkiTitle)"
!define MUI_WELCOMEPAGE_TEXT "$(tokkiText)"
LangString tokkiTitle 1033 "Meet Tokki"
LangString tokkiTitle 1057 "Kenalan dengan Tokki"
LangString tokkiText 1033 "Tokki shows the tokens, cost, and limits of your AI tools, right on your computer.$\r$\n$\r$\nIt only reads the logs that are already there. No account is checked online until you approve it.$\r$\n$\r$\nTokki is installed for you only, so no administrator access is needed.$\r$\n$\r$\nClick Next to continue."
LangString tokkiText 1057 "Tokki menampilkan token, biaya, dan limit alat AI Anda, langsung di komputer Anda.$\r$\n$\r$\nTokki hanya membaca log yang sudah ada. Tidak ada akun yang dicek ke internet sebelum Anda menyetujuinya.$\r$\n$\r$\nTokki dipasang hanya untuk Anda, jadi tidak perlu akses administrator.$\r$\n$\r$\nKlik Lanjut untuk meneruskan."

; Nama pembuatnya juga tertulis di keterangan berkas installer.
VIAddVersionKey "CompanyName" "${MANUFACTURER}"

; Installer dan pencopotnya biasanya tidak terlihat: `tokki.exe --setup` dan `--remove` memainkan pertunjukan layar
; penuhnya, sedangkan NSIS bekerja di belakangnya. Kodenya ada di `src/native/stage`. Halaman biasa hanya tampil bila
; pertunjukannya tidak bisa. Pembaruan dari dalam aplikasi (`/S`, `/P`, `/UPDATE`) melewati keduanya.
!define MUI_CUSTOMFUNCTION_GUIINIT tokkiStage
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.tokkiStage
!define STAGE "$PLUGINSDIR\stage"
Var tokkiProcess
Var tokkiForget
Var tokkiSplash
!define TOKKI_IMAGES "${__FILEDIR__}"

!macro TOKKI_WAIT
  Sleep 40
  System::Call 'kernel32::WaitForSingleObject(p $tokkiProcess, i 0) i .r0'
!macroend

; Logo di tengah layar. Windows memindai aplikasinya beberapa detik sebelum panggungnya boleh tampil.
!macro TOKKI_SPLASH
  File "/oname=$PLUGINSDIR\splash.bmp" "${TOKKI_IMAGES}\splash.bmp"
  System::Call 'user32::LoadImageW(p 0, w "$PLUGINSDIR\splash.bmp", i 0, i 0, i 0, i 0x10) p .r9'
  System::Call 'user32::GetSystemMetrics(i 0) i .r6'
  System::Call 'user32::GetSystemMetrics(i 1) i .r7'
  IntOp $6 $6 / 2
  IntOp $6 $6 - 180
  IntOp $7 $7 / 2
  IntOp $7 $7 - 180
  ; WS_POPUP, WS_VISIBLE, dan SS_BITMAP, di depan jendela lain tanpa mengambil fokus.
  System::Call 'user32::CreateWindowExW(i 0x08000088, w "STATIC", w "Tokki", i 0x9000000E, i r6, i r7, i 360, i 360, p 0, p 0, p 0, p 0) p .r8'
  StrCpy $tokkiSplash $8
  System::Call 'user32::SendMessageW(p r8, i 0x172, p 0, p r9)'
  System::Call 'user32::UpdateWindow(p r8)'
!macroend

; Logonya dilepas begitu panggungnya tampil, atau bila panggungnya tidak bisa tampil.
!macro TOKKI_CLEAR
  ${If} $tokkiSplash <> 0
    System::Call 'user32::DestroyWindow(p $tokkiSplash)'
    StrCpy $tokkiSplash 0
  ${EndIf}
!macroend

; Menjalankan perintah di $5, dan menyimpan prosesnya supaya kode keluarnya bisa dibaca.
!macro TOKKI_START
  System::Call 'user32::AllowSetForegroundWindow(i -1)'
  System::Call '*(&i68) p .r2'
  System::Call '*$2(i 68)'
  System::Call '*(p, p, i, i) p .r3'
  System::Call 'kernel32::CreateProcessW(p 0, w r5, p 0, p 0, i 0, i 0, p 0, p 0, p r2, p r3) i .r0'
  ${If} $0 <> 0
    System::Call '*$3(p .r6, p .r7)'
    System::Call 'kernel32::CloseHandle(p r7)'
    StrCpy $tokkiProcess $6
  ${EndIf}
  System::Free $2
  System::Free $3
!macroend

; Halamannya dilewati, dan jendelanya dipindah ke luar layar tanpa tombol di taskbar.
!macro TOKKI_HIDE
  StrCpy $PassiveMode 1
  System::Call 'user32::SetWindowLongW(p $HWNDPARENT, i -20, i 0x80)'
  System::Call 'user32::SetWindowPos(p $HWNDPARENT, p 0, i -32000, i -32000, i 0, i 0, i 0x15)'
!macroend

; Kode keluarnya ada di $0.
!macro TOKKI_END
  System::Call 'kernel32::GetExitCodeProcess(p $tokkiProcess, *i .r0)'
  System::Call 'kernel32::CloseHandle(p $tokkiProcess)'
!macroend

!macro TOKKI_FINISH
  FileOpen $0 "${STAGE}\done" w
  FileClose $0
  ${Do}
    !insertmacro TOKKI_WAIT
  ${LoopUntil} $0 = 0
  !insertmacro TOKKI_END
!macroend

; Fungsi yang memakai variabel Tauri harus ditulis setelah variabelnya, jadi letaknya di sini.
!macro NSIS_HOOK_PREFINISHPAGE
  Function tokkiStage
    StrCpy $tokkiProcess 0
    ${If} $PassiveMode = 1
    ${OrIf} $UpdateMode = 1
      Return
    ${EndIf}
    InitPluginsDir
    !insertmacro TOKKI_SPLASH
    SetOutPath "${STAGE}"
    ; Namanya berbeda, supaya tidak dikira Tokki yang sedang berjalan.
    File "/oname=TokkiSetup.exe" "${MAINBINARYSRCPATH}"
    SetOutPath "$PLUGINSDIR"
    ReadRegStr $4 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ; Pembaruan tidak membuat lagi pintasan yang sudah dihapus penggunanya.
    StrCpy $8 1
    ${If} $4 != ""
    ${AndIfNot} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
      StrCpy $8 0
    ${EndIf}
    System::Call 'kernel32::GetCurrentProcessId() i .r1'
    StrCpy $5 '"${STAGE}\TokkiSetup.exe" --setup "${STAGE}" $1 $LANGUAGE "$INSTDIR" "${PRODUCTNAME}" $8 "$4"'
    !insertmacro TOKKI_START
    ${If} $tokkiProcess = 0
      !insertmacro TOKKI_CLEAR
      Return
    ${EndIf}
    ${Do}
      FindWindow $1 "TokkiStage"
      ${If} $1 <> 0
        !insertmacro TOKKI_CLEAR
      ${EndIf}
      !insertmacro TOKKI_WAIT
      ${If} ${FileExists} "${STAGE}\go"
        FileOpen $1 "${STAGE}\go" r
        FileReadUTF16LE $1 $2
        FileClose $1
        ${If} $2 != ""
          StrCpy $INSTDIR $2
        ${EndIf}
        !insertmacro TOKKI_HIDE
        Return
      ${EndIf}
    ${LoopUntil} $0 = 0
    !insertmacro TOKKI_CLEAR
    !insertmacro TOKKI_END
    StrCpy $tokkiProcess 0
    ${If} $0 = 12
      Quit
    ${EndIf}
  FunctionEnd

  Function .onInstFailed
    ; Jendelanya tidak terlihat, jadi pertunjukannya yang menjelaskan kegagalannya.
    ${If} $tokkiProcess <> 0
      Quit
    ${EndIf}
  FunctionEnd

  Function un.tokkiStage
    StrCpy $tokkiProcess 0
    ${If} $PassiveMode = 1
    ${OrIf} $UpdateMode = 1
      Return
    ${EndIf}
    InitPluginsDir
    !insertmacro TOKKI_SPLASH
    CreateDirectory "${STAGE}"
    CopyFiles /SILENT "$INSTDIR\${MAINBINARYNAME}.exe" "${STAGE}\TokkiSetup.exe"
    System::Call 'kernel32::GetCurrentProcessId() i .r1'
    StrCpy $5 '"${STAGE}\TokkiSetup.exe" --remove "${STAGE}" $1 $LANGUAGE'
    !insertmacro TOKKI_START
    ${If} $tokkiProcess = 0
      !insertmacro TOKKI_CLEAR
      Return
    ${EndIf}
    ${Do}
      FindWindow $1 "TokkiStage"
      ${If} $1 <> 0
        !insertmacro TOKKI_CLEAR
      ${EndIf}
      !insertmacro TOKKI_WAIT
      ${If} ${FileExists} "${STAGE}\go"
        ${If} ${FileExists} "${STAGE}\forget"
          StrCpy $tokkiForget 1
        ${EndIf}
        !insertmacro TOKKI_HIDE
        Return
      ${EndIf}
    ${LoopUntil} $0 = 0
    !insertmacro TOKKI_CLEAR
    !insertmacro TOKKI_END
    StrCpy $tokkiProcess 0
    ${If} $0 = 12
      Quit
    ${EndIf}
  FunctionEnd

  Function un.onUninstFailed
    ${If} $tokkiProcess <> 0
      Quit
    ${EndIf}
  FunctionEnd
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $tokkiProcess <> 0
    ${If} ${FileExists} "${STAGE}\plain"
      Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
    !insertmacro TOKKI_FINISH
    ${If} $0 = 10
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--welcomed"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Data Tokki tidak disimpan di folder bawaan Tauri, jadi kotak "hapus data" bawaannya tidak pernah menyentuhnya.
  ${If} $tokkiForget = 1
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RmDir /r "$APPDATA\Tokki"
  ${EndIf}
  ${If} $tokkiProcess <> 0
    !insertmacro TOKKI_FINISH
  ${EndIf}
!macroend
