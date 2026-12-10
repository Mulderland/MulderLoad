!define MUI_WELCOMEPAGE_TEXT "\
This is an Enhancement Pack for Wo Long: Fallen Dynasty that lets you:$\r$\n\
- Support custom resolutions (including 32:9)$\r$\n\
- Adjust the FOV (including at standard resolutions)$\r$\n\
- Customize HUD positioning$\r$\n\
- Fix ultrawide cutscenes (remove letterboxing)$\r$\n\
- Skip the intro logos$\r$\n\
$\r$\n\
Everything is configurable through the MulderConfig UI.$\r$\n\
$\r$\n\
${TXT_WELCOMEPAGE_MULDERLAND_2}$\r$\n\
$\r$\n\
Special thanks to Lyall, whose WoLongFix this pack is largely based on!"

!define MUI_FINISHPAGE_RUN "$INSTDIR\MulderConfig.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Run MulderConfig"
!include "..\..\includes\templates\SelectTemplate.nsh"

Name "Wo Long: Fallen Dynasty [Enhancement Pack]"

SectionGroup /e "Improvements configurable via MulderConfig"
    Section "No-Intro v0.1 (by Gametism)"
        SectionIn RO
        SetOutPath "$INSTDIR\.MulderConfig\NoIntro\scripts"

        !insertmacro DOWNLOAD_1 "https://www.nexusmods.com/wolongfallendynasty/mods/36?tab=files&file_id=69" \
                                "WLFDNo-IntroFix-v.0.1 36 0.1 2026-11-14T10-48Z pe8scfqEn.zip" \
                                "387f87d603c521a1f20a1b920e0f615987f5d36c96333776d3d412699f7c4be2"

        !insertmacro NSISUNZ_EXTRACT_ONE "WLFDNo-IntroFix-v.0.1 36 0.1 2026-11-14T10-48Z pe8scfqEn.zip" ".\" "scripts\WoLong-No-Intro.asi" ""
        !insertmacro NSISUNZ_EXTRACT_ONE "WLFDNo-IntroFix-v.0.1 36 0.1 2026-11-14T10-48Z pe8scfqEn.zip" ".\" "scripts\WoLong-No-Intro.ini" "AUTO_DELETE"
        AddSize 14
    SectionEnd

    Section "Ultimate ASI Loader v10.1.2 (by ThirteenAG)"
        SectionIn RO
        SetOutPath "$INSTDIR\.MulderConfig\UltimateASILoader"

        !insertmacro DOWNLOAD_1 "https://github.com/ThirteenAG/Ultimate-ASI-Loader/releases/download/v10.1.2/Ultimate-ASI-Loader_x64.zip" \
                                "Ultimate-ASI-Loader_x64.zip" \
                                "46465e70c0ea37659c9ed65d72f51d352a9beb8a1ae1296381e1f0c99cea0084"

        !insertmacro NSISUNZ_EXTRACT "Ultimate-ASI-Loader_x64.zip" ".\" "AUTO_DELETE"
        AddSize 7303

        !insertmacro WINE_DLL_OVERRIDE_APP "WoLong.exe" "dinput8" "native,builtin"
    SectionEnd

    Section "Ultrawide Fix & more (WoLongFix v1.02 by LyAll)"
        SectionIn RO
        SetOutPath "$INSTDIR\.MulderConfig\WoLongFix\scripts"

        !insertmacro DOWNLOAD_1 "https://codeberg.org/Lyall/WoLongFix/releases/download/0.0.2/WoLongFix_0.0.2.zip" \
                                "WoLongFix.zip" \
                                "9b364cb72c3b25a0208120b0e02b552891ab458956aeb835777504613a20853e"

        !insertmacro NSISUNZ_EXTRACT_ONE "WoLongFix.zip" ".\" "WoLongFix.asi" ""
        !insertmacro NSISUNZ_EXTRACT_ONE "WoLongFix.zip" ".\" "WoLongFix.ini" "AUTO_DELETE"
        AddSize 1148
    SectionEnd

    Section
        !insertmacro INSTALL_MULDERCONFIG "$INSTDIR" "resources"
    SectionEnd
SectionGroupEnd

Function .onInit
    StrCpy $SELECT_FILENAME "WoLong.exe"
    StrCpy $SELECT_STEAM_FOLDER "WoLongFallenDynasty"
FunctionEnd
