!define MUI_WELCOMEPAGE_TEXT "\
WARNING: This installer does not include original game files. You must provide your own copy of the game. Tested with the US release; should also work with EUR and JAP releases.$\r$\n\
$\r$\n\
It installs the unofficial sh1pc port, along with:$\r$\n\
- Mulderland's default config && controls$\r$\n\
- HD Maps$\r$\n\
- Upscaled Cutscenes (by edmaxx507)$\r$\n\
- Upscaled Textures (isaac3030) working with HD Fonts$\r$\n\
$\r$\n\
${TXT_WELCOMEPAGE_MULDERLAND_1}$\r$\n\
Silent Hill is a trademark of Konami. This project is not affiliated with, endorsed by, or associated with Konami or any of the original developers."

!include "..\..\includes\templates\ByofTemplate.nsh"

; .......................................................................USA...................................Europe ...............................Japan...............
!insertmacro BYOF_DEFINE "CD" "Images files|*.bin" "34278d31d9b9b12b3b5db5e45bcbe548991ecbc7,ca67a93e507b999a0040242362162e442f2ba07e,0b6fb8da7883789cc8b671efa07ffe2a13c87bf6"
!insertmacro BYOF_PAGE_CREATE
!insertmacro BYOF_WRITE_ENABLE_NEXT_BUTTON

Name "Silent Hill"
InstallDir "C:\MulderLoad\Silent Hill"

SectionGroup /e "sh1pc v0.95 'final-beta'"
    Section
        AddSize 116369
        SetOutPath "$INSTDIR"

        !insertmacro DOWNLOAD_2 "https://gaithub.com/SlickAmogus/sh1pc/releases/download/final-beta/SHPC_rt-2026.12.19.7.zip" \
                                "https://cdn.mulderload.eu/games/silent-hill/port/SHPC_rt-2026.12.19.7.zip" \
                                "SHPC.zip" \
                                "f6b59f211598f7e351a08900174c3307dd7b72d9e16f11cd6349aee7276f08b4"

        !insertmacro NSISUNZ_EXTRACT "SHPC.zip" ".\" "AUTO_DELETE"
    SectionEnd

    Section "Copy image to correct location"
        AddSize 610304
        SetOutPath "$INSTDIR\gamedata"
        CopyFiles /SILENT "$byofPath_CD" "$INSTDIR\gamedata"
    SectionEnd

    Section "Mulderland's default config & controls"
        SetOutPath "$INSTDIR"
        File resources\config.cfg
    SectionEnd
SectionGroupEnd

SectionGroup /e "Graphical improvements"
    Section "HD Maps"
        AddSize 103115
        SetOutPath "$INSTDIR\@mulderload\HD-Maps"

        !insertmacro DOWNLOAD_1 "https://github.com/SlickAmogus/sh1pc/releases/download/qol-mods/HD-Maps.zip" \
                                "HD-Maps.zip" \
                                "b30fe13583702fc9f029054b99ba91dac1a6e5db4ddfef0864ba7eaff7a8f4ae"

        !insertmacro NSISUNZ_EXTRACT "HD-Maps.zip" ".\" "AUTO_DELETE"

        RMDir /r "$INSTDIR\gamedata\load\TIM"
        CreateDirectory "$INSTDIR\gamedata\load\TIM"
        !insertmacro FOLDER_MERGE "$INSTDIR\@mulderload\HD-Maps\load\TIM" "$INSTDIR\gamedata\load\TIM"
    SectionEnd

    Section "UHD Enhanced Cutscenes (by edmaxx507)"
        AddSize 1066923
        SetOutPath "$INSTDIR\gamedata\fmv"

        # Repack of https://gamebanana.com/mods/688001: Duplicates removed, alt Intro FMVs (with VO and Subs)
        !insertmacro DOWNLOAD_RANGE "https://cdn.mulderload.eu/games/silent-hill/impr_video/SHPC_4K60FPS_Cutscenes [Repack-MLD].7z.001" \
                                    "SHPC_4K60FPS_Cutscenes [Repack-MLD].7z.001" \
                                    "69d108c2fd346cb79413a9ecf343c6bcd316b393654c5cc42e7fd6b7fa87943c" \
                                    3

        !insertmacro NSIS7Z_EXTRACT "SHPC_4K60FPS_Cutscenes [Repack-MLD].7z.001" ".\" ""
        !insertmacro DELETE_RANGE "SHPC_4K60FPS_Cutscenes [Repack-MLD].7z.001" 3
    SectionEnd

    Section "Pack Texture HD x4 (by isaac3030)"
        AddSize 2638894
        SetOutPath "$INSTDIR\gamedata\texturemods\textures_4x"

        # Repack of https://gbatemp.net/threads/psx-silent-hill-pack-texture-hd-x4-pal-eur-sles-01514-duckstation.680723/
        !insertmacro DOWNLOAD_RANGE "https://cdn.mulderload.eu/games/silent-hill/impr_gfx/Pack Texture HD x4 [Repack-MLD].7z.001" \
                                    "Pack Texture HD x4 [Repack-MLD].7z.001" \
                                    "e483f65026fa57bb4359331eb3c25dfb544938500d2fb48b18bbe57b6c2eea24" \
                                    5

        !insertmacro NSIS7Z_EXTRACT "Pack Texture HD x4 [Repack-MLD].7z.001" ".\" ""
        !insertmacro DELETE_RANGE "Pack Texture HD x4 [Repack-MLD].7z.001" 5

        # Remove upscaled fonts that conflicts with FontsHD (at least when using EUR image)
        Delete texupload-P4-1347F04538EDC50C-8B43D0AB5707EDC7-64x96-0-0-252x64-P0-15.png
        Delete texupload-P4-1347F04538EDC50C-8B43D0AB5707EDC7-64x96-0-0-252x96-P0-15.png
        Delete texupload-P4-1347F04538EDC50C-8B43D0AB5707EDC7-64x96-0-0-256x96-P0-15.png
    SectionEnd
SectionGroupEnd

Section
    RMDir /r "$INSTDIR\@mulderload"
SectionEnd

Function .onInit
    !insertmacro DETECT_OS $R0
    ${If} $R0 == "Linux"
        ReadEnvStr $R0 STEAM_APP_PATH
        ${If} $R0 != ""
            MessageBox MB_ICONEXCLAMATION \
                "This installer should not be run through Protontricks.$\r$\n\
                $\r$\n\
                Please run it directly with Wine, or temporarily add it to Steam as a non-Steam game."
            Quit
        ${EndIf}
        ReadEnvStr $R0 "USER"
        StrCpy $INSTDIR "Z:\home\$R0\Mulderland\Silent Hill"
    ${EndIf}
FunctionEnd
