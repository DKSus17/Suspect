@echo off
rem Bogdy Menu - make the ready-to-install zip: dist\BogdyMenu-<version>-victory.zip (+ .sha256)
rem
rem   release-bogdy.bat
rem
rem Builds BogdyMenu.asi (build.bat), takes ViceHook.dll from build\ViceHook.dll (tools\fetch_vicehook.ps1 gets the
rem exact SHA-pinned binary listed in NOTICE-SOURCES.txt) or from VICEHOOK_DLL, and zips:
rem   mods\BogdyMenu.asi, mods\ViceHook.dll, mods\BogdyMenu\ (data), licenses\, NOTICE.txt, CHANGELOG.md, INSTALL.txt
setlocal EnableExtensions
cd /d "%~dp0"
rem Started from PowerShell 7, Windows PowerShell would inherit its module path and miss its own cmdlets.
set "PSModulePath="

set "VER="
for /f "tokens=3" %%V in ('findstr /c:"MENU_VERSION_STRING" src\version.h') do set "VER=%%~V"
if not defined VER (echo Could not read MENU_VERSION_STRING from src\version.h & goto fail)
echo Bogdy Menu %VER%

cmd /d /c ""%~dp0build.bat" < nul"
if errorlevel 1 goto fail
if not exist build\BogdyMenu.asi (echo build\BogdyMenu.asi is missing & goto fail)

if "%VICEHOOK_DLL%"=="" set "VICEHOOK_DLL=%~dp0build\ViceHook.dll"
if not exist "%VICEHOOK_DLL%" (
  powershell -NoProfile -ExecutionPolicy Bypass -File tools\fetch_vicehook.ps1 || goto fail
)
if not exist "%VICEHOOK_DLL%" (echo ViceHook.dll not found at %VICEHOOK_DLL% & goto fail)

certutil -hashfile "%VICEHOOK_DLL%" SHA256 | findstr /i /x "f9925ee7590e8d06f4d4e8a0e1ea7922a268b86b993008e852df206a63cd406b" >nul
if errorlevel 1 (echo ViceHook.dll is not the pinned build in NOTICE-SOURCES.txt & goto fail)

set "NAME=BogdyMenu-%VER%-victory"
set "STAGE=%~dp0dist\%NAME%"
if exist "%STAGE%" rmdir /s /q "%STAGE%"
if exist "dist\%NAME%.zip" del /q "dist\%NAME%.zip"
mkdir "%STAGE%\mods\BogdyMenu" "%STAGE%\licenses" || goto fail
copy /y build\BogdyMenu.asi "%STAGE%\mods\" >nul || goto fail
copy /y "%VICEHOOK_DLL%" "%STAGE%\mods\ViceHook.dll" >nul || goto fail
xcopy /e /i /q /y data "%STAGE%\mods\BogdyMenu" >nul || goto fail
copy /y CHANGELOG.md "%STAGE%\CHANGELOG.md" >nul || goto fail
copy /y NOTICE "%STAGE%\NOTICE.txt" >nul || goto fail
copy /y LICENSE "%STAGE%\licenses\BogdyMenu-LICENSE.txt" >nul || goto fail
copy /y NOTICE "%STAGE%\licenses\BogdyMenu-NOTICE.txt" >nul || goto fail
copy /y sdk\vicehook\LICENSE "%STAGE%\licenses\ViceHook-LICENSE.txt" >nul || goto fail
copy /y sdk\vicehook\NOTICE.md "%STAGE%\licenses\ViceHook-NOTICE.md" >nul || goto fail
copy /y release\NOTICE-THIRD-PARTY.txt "%STAGE%\licenses\NOTICE-THIRD-PARTY.txt" >nul || goto fail
copy /y release\THIRD-PARTY.txt "%STAGE%\licenses\THIRD-PARTY.txt" >nul || goto fail
copy /y release\INSTALL-bogdy.txt "%STAGE%\INSTALL.txt" >nul || goto fail
powershell -NoProfile -Command "$p='%STAGE%\INSTALL.txt'; [IO.File]::WriteAllText($p, [IO.File]::ReadAllText($p).Replace('{VERSION}','%VER%'))" || goto fail

"%SystemRoot%\System32\tar.exe" -a -c -f "%~dp0dist\%NAME%.zip" -C "%STAGE%" INSTALL.txt NOTICE.txt CHANGELOG.md mods licenses || goto fail
powershell -NoProfile -Command "$fs=[IO.File]::OpenRead('%~dp0dist\%NAME%.zip'); $h=-join ([Security.Cryptography.SHA256]::Create().ComputeHash($fs) | ForEach-Object { $_.ToString('x2') }); $fs.Dispose(); [IO.File]::WriteAllText('%~dp0dist\%NAME%.zip.sha256', $h + '  %NAME%.zip'); 'dist\%NAME%.zip  sha256:' + $h" || goto fail
echo Made dist\%NAME%.zip
exit /b 0

:fail
echo Release stopped.
exit /b 1
