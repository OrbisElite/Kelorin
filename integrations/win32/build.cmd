@echo off
rem ==========================================================================
rem KELORIN / Native shell integration build
rem
rem Purpose  : Build the read-only viewer and thumbnail/preview provider.
rem Scope    : Independent, general-purpose Kelorin development.
rem Note     : The language engine is built separately with make engine.
rem
rem © Orbis Elite, Inc.
rem ==========================================================================
setlocal
cd /d "%~dp0\..\.."
if not exist build mkdir build
if exist build\desktop-win32 (
    echo Build output exists. Move it aside before rebuilding.
    exit /b 1
)
mkdir build\desktop-win32
cl /nologo /std:c11 /utf-8 /O2 /W4 /c preview\thumbnail.c /Fobuild\desktop-win32\thumbnail.obj
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /utf-8 /EHsc /O2 /W4 /LD integrations\win32\SourceShell.cpp build\desktop-win32\thumbnail.obj /Febuild\desktop-win32\KelorinSource.dll /Fobuild\desktop-win32\ /link /DEF:integrations\win32\SourceShell.def /MACHINE:X64 ole32.lib uuid.lib user32.lib gdi32.lib
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /utf-8 /EHsc /O2 /W4 integrations\win32\Viewer.cpp /Febuild\desktop-win32\KelorinViewer.exe /Fobuild\desktop-win32\ /link /SUBSYSTEM:WINDOWS /MACHINE:X64 user32.lib gdi32.lib shell32.lib
if errorlevel 1 exit /b 1
copy /y integrations\resources\kelorin-document.ico build\desktop-win32\KelorinDocument.ico >nul
if errorlevel 1 exit /b 1
copy /y integrations\resources\kelorin-document.ico build\desktop-win32\KelorinSource.ico >nul
if errorlevel 1 exit /b 1
copy /y Assets\Developer\Desktop\kelorin-developer-brand-dark-transparent.ico build\desktop-win32\KelorinDeveloper.ico >nul
if errorlevel 1 exit /b 1
echo Built developer artifacts only. Nothing has been registered or installed.
