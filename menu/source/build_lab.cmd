@echo off
rem Bogdy Menu - a developer build with the lab in it (src\lab.cpp: mods\BogdyMenu\lab.run commands, screenshots, key
rem presses). Double-click it. Never ship this build: release.bat builds the release without the lab and refuses a
rem BogdyMenu.asi that has it. The same as running: build.bat lab
call "%~dp0build.bat" lab
