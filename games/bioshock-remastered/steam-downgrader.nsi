!define MUI_WELCOMEPAGE_TEXT "\
This downgrader is intended for the 11 December 2026 version of BioShock: Legacy Edition on Steam.$\r$\n\
$\r$\n\
It allows you to revert your game to BioShock: Remastered (31 August 2022), restoring compatibility with most mods, including Mulderland's own Enhancement Pack.$\r$\n\
$\r$\n\
${TXT_WELCOMEPAGE_MULDERLAND_3}"

!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Buy me a coffee? :)"
!define MUI_FINISHPAGE_RUN_FUNCTION "OpenKofi"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define ON_SELECTED_FILE
!include "..\..\includes\templates\SelectTemplate.nsh"
!include "..\..\includes\tools\XDelta3.nsh"

Name "BioShock: Legacy Edition [Steam Downgrader]"

Function OnSelectedFile
    !insertmacro STACKFRAME_BEGIN 0 2
    !insertmacro FILE_HASH_EQUALS "$INSTDIR\Build\Final\BioshockHD.exe" "0ded0a4ea95a313abd48fea77c1cfdb77db38405" $R0
     ${If} "$R0" == "1"
        MessageBox MB_OK "Correct game version detected!$\r$\nGame version: Legacy Edition (11 December 2026)$\r$\n$\r$\nYou may proceed."
        StrCpy $R1 1
    ${Else}
        MessageBox MB_ICONEXCLAMATION "Unsupported Bioshock version detected.$\r$\n$\r$\nThis downgrader only supports the Steam version of Bioshock: Legacy Edition (11 December 2026)."
        StrCpy $R1 0
    ${EndIf}
    !insertmacro STACKFRAME_RETURN 0 2 $R1
    !insertmacro STACKFRAME_END 0 2
FunctionEnd

Section "Downgrade Legacy (2026-12-11) to Remastered (2022-08-31)"
    AddSize 303862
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
    Delete "ContentBaked\pc\Localizedcht.lbf"
    Delete "ContentBaked\pc\Localizedkor.lbf"
    Delete "ContentBaked\pc\Maps\0-Lighthouse_cht.bsm"
    Delete "ContentBaked\pc\Maps\0-Lighthouse_kor.bsm"
    Delete "ContentBaked\pc\Maps\1-Medical_cht.bsm"
    Delete "ContentBaked\pc\Maps\1-Medical_kor.bsm"
    Delete "ContentBaked\pc\Maps\1-Welcome_cht.bsm"
    Delete "ContentBaked\pc\Maps\1-Welcome_kor.bsm"
    Delete "ContentBaked\pc\Maps\2-Fisheries_cht.bsm"
    Delete "ContentBaked\pc\Maps\2-Fisheries_kor.bsm"
    Delete "ContentBaked\pc\Maps\2-SubBay_cht.bsm"
    Delete "ContentBaked\pc\Maps\2-SubBay_kor.bsm"
    Delete "ContentBaked\pc\Maps\3-Arcadia_cht.bsm"
    Delete "ContentBaked\pc\Maps\3-Arcadia_kor.bsm"
    Delete "ContentBaked\pc\Maps\3-Market_cht.bsm"
    Delete "ContentBaked\pc\Maps\3-Market_kor.bsm"
    Delete "ContentBaked\pc\Maps\4-Recreation_cht.bsm"
    Delete "ContentBaked\pc\Maps\4-Recreation_kor.bsm"
    Delete "ContentBaked\pc\Maps\5-Hephaestus_cht.bsm"
    Delete "ContentBaked\pc\Maps\5-Hephaestus_kor.bsm"
    Delete "ContentBaked\pc\Maps\5-Ryan_cht.bsm"
    Delete "ContentBaked\pc\Maps\5-Ryan_kor.bsm"
    Delete "ContentBaked\pc\Maps\6-Resi_cht.bsm"
    Delete "ContentBaked\pc\Maps\6-Resi_kor.bsm"
    Delete "ContentBaked\pc\Maps\6-Slums_cht.bsm"
    Delete "ContentBaked\pc\Maps\6-Slums_kor.bsm"
    Delete "ContentBaked\pc\Maps\7-BossFight_cht.bsm"
    Delete "ContentBaked\pc\Maps\7-BossFight_kor.bsm"
    Delete "ContentBaked\pc\Maps\7-Gauntlet_cht.bsm"
    Delete "ContentBaked\pc\Maps\7-Gauntlet_kor.bsm"
    Delete "ContentBaked\pc\Maps\7-Science_cht.bsm"
    Delete "ContentBaked\pc\Maps\7-Science_kor.bsm"
    Delete "ContentBaked\pc\Maps\Autoplay_cht.bsm"
    Delete "ContentBaked\pc\Maps\Autoplay_kor.bsm"
    Delete "ContentBaked\pc\Maps\ChallengeRoomCombat_cht.bsm"
    Delete "ContentBaked\pc\Maps\ChallengeRoomCombat_kor.bsm"
    Delete "ContentBaked\pc\Maps\ChallengeRoomDecoy_cht.bsm"
    Delete "ContentBaked\pc\Maps\ChallengeRoomDecoy_kor.bsm"
    Delete "ContentBaked\pc\Maps\ChallengeRoomElectric_cht.bsm"
    Delete "ContentBaked\pc\Maps\ChallengeRoomElectric_kor.bsm"
    Delete "ContentBaked\pc\Maps\museum_cht.bsm"
    Delete "ContentBaked\pc\Maps\museum_kor.bsm"

    DetailPrint " // Download depot 409711 delta"
    !insertmacro DOWNLOAD_1 "https://cdn.mulderload.eu/games/bioshock-remastered/steam-downgrader/legacy.2026.12.11_to_remastered.2022.08.31/409711.7z" "409711.7z" "cfbac8500102a8407a7eb009a411ffbfea826da1357547fe2191f6b6845b31ac"
    !insertmacro NSIS7Z_EXTRACT "409711.7z" ".\" "AUTO_DELETE"

    DetailPrint " // Apply depot 409711 delta"
    !insertmacro XDELTA3_GET
    !insertmacro XDELTA3_PATCH_FOLDER "$INSTDIR"
    !insertmacro XDELTA3_REMOVE
SectionEnd

Section /o "Block future Steam update"
    SetOutPath "$INSTDIR\..\.."
    DetailPrint " // Block future update (appmanifest_409710.acf)"
    SetFileAttributes "appmanifest_409710.acf" READONLY
SectionEnd

Function .onInit
    StrCpy $SELECT_FILENAME "BioshockHD.exe"
    StrCpy $SELECT_RELATIVE_PATH "Build\Final"
    StrCpy $SELECT_STEAM_FOLDER "BioShock Remastered"
FunctionEnd

Function OpenKofi
    ExecShell "open" "https://www.ko-fi.com/mulderland"
FunctionEnd
