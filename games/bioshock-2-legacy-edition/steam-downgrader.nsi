!define MUI_WELCOMEPAGE_TEXT "\
This downgrader is intended for the 11 December 2026 version of BioShock 2: Legacy Edition on Steam.$\r$\n\
$\r$\n\
It allows you to revert your game to BioShock 2: Remastered (31 August 2022), restoring compatibility with most mods.$\r$\n\
$\r$\n\
${TXT_WELCOMEPAGE_MULDERLAND_3}"

!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Buy me a coffee? :)"
!define MUI_FINISHPAGE_RUN_FUNCTION "OpenKofi"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define ON_SELECTED_FILE
!include "..\..\includes\templates\SelectTemplate.nsh"
!include "..\..\includes\tools\XDelta3.nsh"

Name "BioShock 2: Legacy Edition [Steam Downgrader]"

Function OnSelectedFile
    !insertmacro STACKFRAME_BEGIN 0 2
    !insertmacro FILE_HASH_EQUALS "$INSTDIR\Build\Final\Bioshock2HD.exe" "cada8060bf7f19e09e52215cc17df28b7ea3ca9e" $R0
     ${If} "$R0" == "1"
        MessageBox MB_OK "Correct game version detected!$\r$\nGame version: Legacy Edition (11 December 2026)$\r$\n$\r$\nYou may proceed."
        StrCpy $R1 1
    ${Else}
        MessageBox MB_ICONEXCLAMATION "Unsupported Bioshock 2 version detected.$\r$\n$\r$\nThis downgrader only supports the Steam version of Bioshock 2: Legacy Edition (11 December 2026)."
        StrCpy $R1 0
    ${EndIf}
    !insertmacro STACKFRAME_RETURN 0 2 $R1
    !insertmacro STACKFRAME_END 0 2
FunctionEnd

Section "Downgrade Legacy (2026-12-11) to Remastered (2022-08-31)"
    AddSize 729805
    SetOutPath "$INSTDIR"

    DetailPrint " // Delete files that exist only in Legacy Edition"
    Delete "Build\Final\TwoKOfflineLegalDocumentsJson\PP.json"
    Delete "Build\Final\TwoKOfflineLegalDocumentsJson\TOS.json"
    Delete "Build\Final\TwoKOfflineLegalDocumentsJson\TOS_SCEA.json"
    Delete "Build\Final\TwoKOfflineLegalDocumentsJson\TOS_SCEE.json"
    Delete "ContentBaked\pc\BinkMovies\Credits_2026.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_2K_Logo.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_BSG_Logo.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_LegacyEdition.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_CHN.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_CHT.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_DEU.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_ESP.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_FRA.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_ITA.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_JPN.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Legal_KOR.bik"
    Delete "ContentBaked\pc\BinkMovies\Intro_Unreal_Logo.bik"

    DetailPrint " // Download depot 409721 delta"
    !insertmacro DOWNLOAD_RANGE "https://cdn.mulderload.eu/games/bioshock-2-legacy-edition/steam-downgrader/legacy.2026.12.11_to_remastered.2022.08.31/409721.7z.001" "409721.7z.001" "de017e76481b6909ed74e290d4b59455da17af5fa6711d05946e46de9e7516d1" 2
    !insertmacro NSIS7Z_EXTRACT "409721.7z.001" ".\" ""
    !insertmacro DELETE_RANGE "409721.7z.001" 2

    DetailPrint " // Apply depot 409721 delta"
    !insertmacro XDELTA3_GET
    !insertmacro XDELTA3_PATCH_FOLDER "$INSTDIR"
    !insertmacro XDELTA3_REMOVE
SectionEnd

Section /o "Block future Steam update"
    SetOutPath "$INSTDIR\..\.."
    DetailPrint " // Block future update (appmanifest_409720.acf)"
    SetFileAttributes "appmanifest_409720.acf" READONLY
SectionEnd

Function .onInit
    StrCpy $SELECT_FILENAME "Bioshock2HD.exe"
    StrCpy $SELECT_RELATIVE_PATH "Build\Final"
    StrCpy $SELECT_STEAM_FOLDER "BioShock 2 Remastered"
FunctionEnd

Function OpenKofi
    ExecShell "open" "https://www.ko-fi.com/mulderland"
FunctionEnd
